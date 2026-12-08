import { check, fail, sleep } from 'k6';
import { scenario, vu } from 'k6/execution';
import http from 'k6/http';
import crypto from 'k6/crypto';
import { Counter, Trend } from 'k6/metrics';

const base = (__ENV.ATLAS_STAGING_URL || '').replace(/\/$/, '');
const code = __ENV.ATLAS_STAGING_CODE;
const runs = new Counter('atlas_finalized');
const failed = new Counter('atlas_bad_results');
const concurrency = Number(__ENV.ATLAS_VUS || 100);
const timeoutMode = __ENV.ATLAS_EXPECT_TIMEOUT === 'yes';
const runId = __ENV.ATLAS_RUN_ID || 'local';
const latency = {
    join: new Trend('atlas_join_duration', true),
    joinReplay: new Trend('atlas_join_replay_duration', true),
    questions: new Trend('atlas_questions_duration', true),
    save: new Trend('atlas_save_duration', true),
    saveReplay: new Trend('atlas_save_replay_duration', true),
    confirm: new Trend('atlas_confirm_duration', true),
    submit: new Trend('atlas_submit_duration', true),
    submitReplay: new Trend('atlas_submit_replay_duration', true),
};

export const options = {
    summaryTrendStats: ['med', 'p(95)', 'p(99)', 'max'],
    scenarios: {
        exam_burst: { executor: 'per-vu-iterations', vus: concurrency, iterations: 1, maxDuration: '10m' },
    },
    thresholds: {
        checks: ['rate==1'],
        http_req_failed: ['rate<0.01'],
        'http_req_duration{phase:exam}': ['p(95)<=300'],
        atlas_finalized: [`count==${concurrency}`],
        atlas_bad_results: ['count==0'],
    },
};

export function setup() {
    if (!base.startsWith('https://') || !code || __ENV.ATLAS_ALLOW_LOAD !== 'staging') {
        fail('Set ATLAS_STAGING_URL (HTTPS), ATLAS_STAGING_CODE and ATLAS_ALLOW_LOAD=staging.');
    }
}

function demand(response, label, duration) {
    duration?.add(response.timings.duration);
    if (!check(response, { [label]: (value) => value.status === 200 })) fail(label);
    return response.json();
}

export default function () {
    const tags = { tags: { phase: 'exam' } };
    const detail = http.get(`${base}/q/${code}`, tags);
    if (!check(detail, { 'short link returns 200': (response) => response.status === 200 })) fail('missing exam');
    const csrf = detail.cookies['XSRF-TOKEN']?.[0]?.value;
    if (!csrf) fail('missing CSRF cookie');
    const headers = {
        Accept: 'application/json',
        'Content-Type': 'application/json',
        Origin: base,
        'Sec-Fetch-Site': 'same-origin',
        'X-XSRF-TOKEN': decodeURIComponent(csrf),
    };
    const request = { ...tags, headers };
    const nonce = Array.from(new Uint8Array(crypto.randomBytes(32)), (byte) => byte.toString(16).padStart(2, '0')).join(
        '',
    );
    const joinParams = { ...tags, headers: { ...headers, 'Idempotency-Key': nonce } };
    const body = JSON.stringify({
        participant_name: `K6 ${runId} ${scenario.name} ${vu.idInTest}`,
        ...(__ENV.ATLAS_EXAM_PASSWORD ? { password: __ENV.ATLAS_EXAM_PASSWORD } : {}),
    });
    const joinUrl = `${base}/api/v1/public/exams/${code}/join`;
    const joined = demand(http.post(joinUrl, body, joinParams), 'join succeeds', latency.join);
    const replay = demand(http.post(joinUrl, body, joinParams), 'join replay succeeds', latency.joinReplay);
    if (!check(replay, { 'join replay preserves id': (response) => response.id === joined.id }))
        fail('duplicate attempt');
    if (timeoutMode && !joined.expires_at) fail('timeout fixture needs a finite duration');

    const attemptUrl = `${base}/api/v1/attempts/${joined.id}`;
    const chunk = demand(http.get(`${attemptUrl}/questions`, request), 'question chunk loads', latency.questions);
    const selected = chunk.entries.slice(0, Number(__ENV.ATLAS_QUESTIONS_PER_VU || 6));
    if (selected.length === 0) fail('fixture must contain questions');
    for (const item of selected) {
        sleep(__ENV.ATLAS_SPIKE === 'yes' ? 0 : 0.7 + Math.random() * 2);
        const option = item.options[1].id;
        const url = `${attemptUrl}/answers/${item.id}`;
        const saved = JSON.stringify({ selected_option_id: option, revision: 1 });
        demand(http.put(url, saved, request), 'answer saved', latency.save);
        demand(http.put(url, saved, request), 'save retry accepted', latency.saveReplay);
        if (joined.feedback_mode === 'instant') {
            const confirmation = demand(
                http.post(`${url}/confirm`, JSON.stringify({ selected_option_id: option, revision: 2 }), request),
                'answer confirmed',
                latency.confirm,
            );
            if (!check(confirmation, { 'fixture key is confirmed correct': (row) => row.feedback.is_correct }))
                fail('wrong confirmation for fixture key');
        }
    }
    if (timeoutMode) {
        const clock = demand(http.get(attemptUrl, request), 'sample server clock');
        sleep(Math.max(0, joined.expires_at - clock.server_now) / 1000 + 6);
    }
    const summary = timeoutMode
        ? demand(http.get(`${attemptUrl}/result`, request), 'expired result is available')
        : demand(http.post(`${attemptUrl}/submit`, null, request), 'submitted', latency.submit);
    const retried = demand(
        http.post(`${attemptUrl}/submit`, null, request),
        'submit retry accepted',
        latency.submitReplay,
    );
    const expected = ((10 * selected.length) / chunk.total).toFixed(2);
    const ok = check(summary, {
        'saved answers are all graded': (row) =>
            row.correct_count === selected.length && row.unanswered_count === chunk.total - selected.length,
        'scores and replay agree': (row) =>
            row.score === expected && retried.attempt_id === row.attempt_id && retried.score === expected,
        'final status matches workload': (row) => row.status === (timeoutMode ? 'expired' : 'submitted'),
    });
    failed.add(ok ? 0 : 1);
    if (ok) runs.add(1);
}
