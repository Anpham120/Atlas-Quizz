"""Exercise delegated Atlas Connect access against an isolated HTTPS staging fixture."""

import asyncio
import os
from contextlib import asynccontextmanager
from pathlib import Path
from urllib.parse import parse_qs, unquote, urlsplit
from uuid import uuid4

import httpx
from mcp import ClientSession
from mcp.client.auth import OAuthClientProvider
from mcp.client.streamable_http import streamable_http_client
from mcp.shared.auth import OAuthClientInformationFull, OAuthClientMetadata
from playwright.async_api import async_playwright


class MemoryTokens:
    def __init__(self, client):
        self.client = client
        self.tokens = None

    async def get_tokens(self):
        return self.tokens

    async def set_tokens(self, tokens):
        self.tokens = tokens

    async def get_client_info(self):
        return self.client

    async def set_client_info(self, client):
        self.client = client


class Identity:
    def __init__(self, suffix=""):
        prefix = "ATLAS_MCP_OAUTH_"
        label = suffix or "USER"
        self.username = os.environ[prefix + label]
        self.password = os.environ[f"{prefix}{label}_PASSWORD"]
        self.subject = os.environ[f"{prefix}{'OTHER_' if suffix else ''}SUBJECT"]


@asynccontextmanager
async def connect(browser, endpoint, client_id, redirect_uri, identity):
    metadata = OAuthClientMetadata(redirect_uris=[redirect_uri], token_endpoint_auth_method="none")
    storage = MemoryTokens(OAuthClientInformationFull(**metadata.model_dump(), client_id=client_id))
    page = await browser.new_page()
    callback = asyncio.get_running_loop().create_future()

    redirect = urlsplit(redirect_uri)
    assert redirect.scheme == "http" and redirect.hostname == "127.0.0.1" and redirect.port

    async def receive(request, response):
        try:
            head = (await request.readuntil(b"\r\n\r\n")).decode("ascii")
            method, target, _ = head.split("\r\n", 1)[0].split(" ")
            url = urlsplit(target)
            if method == "GET" and url.path == redirect.path and not callback.done():
                query = parse_qs(url.query)
                if "code" in query and "state" in query:
                    callback.set_result((query["code"][0], query["state"][0]))
                else:
                    callback.set_exception(RuntimeError(f"Issuer rejected authorization ({query.get('error', ['unknown'])[0]})."))
            response.write(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nOK")
            await response.drain()
        finally:
            response.close()

    listener = await asyncio.start_server(receive, redirect.hostname, redirect.port)

    async def authorize(url):
        query = parse_qs(urlsplit(url).query)
        assert query["code_challenge_method"] == ["S256"] and query["resource"] == [endpoint]
        await page.goto(url)
        await page.locator("#username").fill(identity.username)
        await page.locator("#password").fill(identity.password)
        await page.locator("#kc-login").click()

    async def complete():
        try:
            return await asyncio.wait_for(callback, timeout=15)
        except TimeoutError:
            location = urlsplit(page.url)
            alerts = await page.get_by_role("alert").all_text_contents()
            raise RuntimeError(f"No OAuth callback from {location.netloc}{location.path}. {alerts}") from None

    auth = OAuthClientProvider(endpoint, metadata, storage, authorize, complete, timeout=30)
    try:
        async with httpx.AsyncClient(auth=auth, timeout=40) as http:
            async with streamable_http_client(endpoint, http_client=http) as (read, write, _):
                async with ClientSession(read, write) as session:
                    await session.initialize()
                    yield session, storage
    finally:
        await page.close()
        listener.close()
        await listener.wait_closed()


async def call(client, name, args=None):
    result = await client.call_tool(name, args)
    assert not result.isError, result.structuredContent
    return result.structuredContent


async def exercise_mixed(client, teacher, admin, csrf, question, control):
    async def create(title):
        return (await call(client, "create_exam_draft", {"title": title}))["draft_id"]

    def questions(label, count):
        return [{**question, "content": f"{label}, câu {index + 1}. Tính 2 + 2."} for index in range(count)]

    async def import_batch(draft, label, count):
        receipt = await call(client, "add_questions_batch", {
            "draft_id": draft, "idempotency_key": f"mixed-{uuid4().hex}", "questions": questions(label, count),
        })
        assert receipt == {"accepted_count": count}

    fixture = await create("Atlas MCP mixed load exam")
    await import_batch(fixture, "Đề hỗn hợp", 6)
    await call(client, "submit_exam_draft", {"draft_id": fixture})
    published = await teacher.post(f"{admin}/api/v1/admin/drafts/{fixture}/publish", json={}, headers=csrf())
    published.raise_for_status()

    mixed = await create("Atlas MCP mixed import draft")
    (control / "draft-id").write_text(str(mixed))
    marker = control / "exam-code"
    temporary = marker.with_suffix(".tmp")
    temporary.write_text(published.json()["code"])
    temporary.replace(marker)
    async with asyncio.timeout(60):
        while not (control / "participants-active").exists():
            await asyncio.sleep(0.2)
    for batch in range(8):
        await import_batch(mixed, f"Nhập song song, lô {batch + 1}", 25)
    assert (await call(client, "validate_exam_draft", {"draft_id": mixed}))["question_count"] == 200
    (control / "imports-complete").touch()


async def main():
    endpoint = os.environ["ATLAS_MCP_OAUTH_RESOURCE"]
    admin = os.environ["ATLAS_MCP_TEST_URL"].rstrip("/")
    client_id = os.environ["ATLAS_MCP_OAUTH_CLIENT_ID"]
    redirect_uri = os.environ["ATLAS_MCP_OAUTH_REDIRECT"]
    writer, reader = Identity(), Identity("OTHER")
    label = f"OAuth smoke {uuid4().hex[:8]}"

    async with httpx.AsyncClient(timeout=15) as teacher, async_playwright() as playwright:
        unauthenticated = await teacher.post(endpoint)
        assert unauthenticated.status_code == 401
        assert "oauth-protected-resource/mcp" in unauthenticated.headers["WWW-Authenticate"]
        (await teacher.get(f"{admin}/admin/login")).raise_for_status()

        def csrf():
            return {"X-XSRF-TOKEN": unquote(teacher.cookies["XSRF-TOKEN"]), "Accept": "application/json"}

        login = await teacher.post(f"{admin}/admin/login", data={
            "username": os.environ["ATLAS_MCP_TEST_USER"], "password": os.environ["ATLAS_MCP_TEST_PASSWORD"],
        }, headers=csrf())
        assert login.status_code == 302
        granted = []

        async def grant(identity, can_write):
            response = await teacher.post(f"{admin}/api/v1/admin/connections", json={
                "label": label if can_write else f"{label} chỉ đọc",
                "oauth_subject": identity.subject, "oauth_client_id": client_id,
                "allow_write": can_write, "allow_submit": can_write,
            }, headers=csrf())
            response.raise_for_status()
            assert "token" not in response.json()
            entry = response.json()["id"]
            granted.append(entry)
            return entry

        async def revoke(entry):
            (await teacher.delete(f"{admin}/api/v1/admin/connections/{entry}", headers=csrf())).raise_for_status()
            granted.remove(entry)

        browser = await playwright.chromium.launch()
        try:
            first = await grant(writer, True)
            await grant(reader, False)
            async with connect(browser, endpoint, client_id, redirect_uri, writer) as (client, tokens):
                names = {tool.name for tool in (await client.list_tools()).tools}
                assert names == {"get_question_schema", "parse_txt_exam", "create_exam_draft", "add_questions_batch",
                                 "validate_exam_draft", "submit_exam_draft", "get_exam_draft"}
                schema = await call(client, "get_question_schema")
                parsed = await call(client, "parse_txt_exam", {"text": schema["txt_template"]})
                draft = await call(client, "create_exam_draft", {"title": label})
                draft_id = draft["draft_id"]
                batch = {"draft_id": draft_id, "idempotency_key": f"oauth-{uuid4().hex}",
                         "questions": [parsed["questions"][0]["question"]]}
                assert await call(client, "add_questions_batch", batch) == {"accepted_count": 1}
                assert await call(client, "add_questions_batch", batch) == {"accepted_count": 1}
                assert (await call(client, "validate_exam_draft", {"draft_id": draft_id}))["can_submit"]
                assert await call(client, "submit_exam_draft", {"draft_id": draft_id}) == {"status": "pending_review"}
                assert tokens.tokens is not None
                bearer = tokens.tokens.access_token
                if control := os.environ.get("ATLAS_MCP_MIXED_CONTROL"):
                    await exercise_mixed(client, teacher, admin, csrf, parsed["questions"][0]["question"], Path(control))

            async with connect(browser, endpoint, client_id, redirect_uri, reader) as (client, _):
                other = await client.call_tool("get_exam_draft", {"draft_id": draft_id})
                denied = await client.call_tool("create_exam_draft", {"title": "Không có quyền ghi"})
                assert other.isError and other.structuredContent["status"] == 404
                assert denied.isError and denied.structuredContent["status"] == 403

            review = await teacher.get(f"{admin}/admin/review")
            assert review.status_code == 200 and label in review.text
            await revoke(first)
            assert (await teacher.post(endpoint, headers={"Authorization": f"Bearer {bearer}"})).status_code == 401
        finally:
            await browser.close()
            for entry in granted[:]:
                await revoke(entry)

    print("MCP SDK verified remote HTTPS discovery, PKCE, audience, draft, batch replay, review, isolation and revocation.")


if __name__ == "__main__":
    asyncio.run(main())
