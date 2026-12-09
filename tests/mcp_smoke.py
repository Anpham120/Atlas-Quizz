"""Exercise Atlas Connect on an isolated local database with the official Python MCP SDK."""

import asyncio
import os
from urllib.parse import unquote, urlparse
from uuid import uuid4

import httpx
from mcp import ClientSession
from mcp.client.streamable_http import streamable_http_client


async def main():
    origin = os.environ["ATLAS_MCP_TEST_URL"].rstrip("/")
    assert urlparse(origin).hostname in {"127.0.0.1", "localhost", "::1"}
    endpoint = f"{origin}/mcp"
    label = f"Smoke MCP {uuid4().hex[:8]}"
    async with httpx.AsyncClient(timeout=10) as teacher:
        anonymous = await teacher.post(endpoint)
        assert anonymous.status_code == 401
        (await teacher.get(f"{origin}/admin/login")).raise_for_status()

        def csrf():
            return {"X-XSRF-TOKEN": unquote(teacher.cookies["XSRF-TOKEN"]), "Accept": "application/json"}

        logged_in = await teacher.post(
            f"{origin}/admin/login",
            data={
                "username": os.environ["ATLAS_MCP_TEST_USER"],
                "password": os.environ["ATLAS_MCP_TEST_PASSWORD"],
            },
            headers=csrf(),
        )
        assert logged_in.status_code == 302, logged_in.status_code

        async def issue(name, write, submit):
            response = await teacher.post(
                f"{origin}/api/v1/admin/connections",
                json={"label": name, "allow_write": write, "allow_submit": submit},
                headers=csrf(),
            )
            response.raise_for_status()
            return response.json()

        first = await issue(label, True, True)
        reader = await issue(f"{label} đọc", False, False)
        try:
            async with httpx.AsyncClient(headers={"Authorization": f"Bearer {first['token']}"}) as transport:
                async with streamable_http_client(endpoint, http_client=transport) as (read, write, _):
                    async with ClientSession(read, write) as client:
                        await client.initialize()
                        names = {tool.name for tool in (await client.list_tools()).tools}
                        assert names == {
                            "get_question_schema", "create_exam_draft", "add_questions_batch", "parse_txt_exam",
                            "validate_exam_draft", "submit_exam_draft", "get_exam_draft",
                        }, names

                        async def call(name, args=None):
                            result = await client.call_tool(name, args)
                            assert not result.isError, result.structuredContent
                            return result.structuredContent

                        schema = await call("get_question_schema")
                        assert schema["options_required"] == ["A", "B", "C", "D"]
                        parsed = await call("parse_txt_exam", {"text": schema["txt_template"]})
                        assert parsed["total"] == 1 and not parsed["errors"]
                        draft = await call("create_exam_draft", {"title": label})
                        draft_id = draft["draft_id"]
                        batch = {
                            "draft_id": draft_id, "idempotency_key": f"mcp-{uuid4().hex}",
                            "questions": [parsed["questions"][0]["question"]],
                        }
                        assert await call("add_questions_batch", batch) == {"accepted_count": 1}
                        assert await call("add_questions_batch", batch) == {"accepted_count": 1}
                        valid = await call("validate_exam_draft", {"draft_id": draft_id})
                        assert valid["question_count"] == 1 and valid["can_submit"]
                        assert await call("submit_exam_draft", {"draft_id": draft_id}) == {"status": "pending_review"}
                        state = await call("get_exam_draft", {"draft_id": draft_id})
                        assert state["status"] == "pending_review"
                        locked = await client.call_tool("add_questions_batch", {**batch, "idempotency_key": "after-submit"})
                        assert locked.isError and locked.structuredContent["status"] == 409

            async with httpx.AsyncClient(headers={"Authorization": f"Bearer {reader['token']}"}) as transport:
                async with streamable_http_client(endpoint, http_client=transport) as (read, write, _):
                    async with ClientSession(read, write) as client:
                        await client.initialize()
                        other = await client.call_tool("get_exam_draft", {"draft_id": draft_id})
                        assert other.isError and other.structuredContent["status"] == 404
                        denied = await client.call_tool("create_exam_draft", {"title": "Phải bị chặn"})
                        assert denied.isError and denied.structuredContent["status"] == 403
            review = await teacher.get(f"{origin}/admin/review")
            assert review.status_code == 200 and label in review.text
        finally:
            for connection in (first, reader):
                revoked = await teacher.delete(f"{origin}/api/v1/admin/connections/{connection['id']}", headers=csrf())
                revoked.raise_for_status()

        final = await teacher.post(endpoint, headers={"Authorization": f"Bearer {first['token']}"})
        assert final.status_code == 401
    print("Official MCP client verified discovery, schema, TXT parse, draft, batch replay, submit, scopes, isolation and revocation.")


if __name__ == "__main__":
    asyncio.run(main())
