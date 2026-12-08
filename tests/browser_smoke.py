"""Exercise the teacher and participant workflow against a disposable Atlas database."""

import os
import re
from urllib.parse import urlparse
from uuid import uuid4

from playwright.sync_api import expect, sync_playwright


def main():
    base = os.environ["ATLAS_BROWSER_TEST_URL"].rstrip("/")
    assert urlparse(base).hostname in {"127.0.0.1", "localhost", "::1"}
    title = f"Kiểm thử Chromium {uuid4().hex[:8]}"
    participant_name = "Thí sinh đồng bộ lại"
    with sync_playwright() as playwright:
        browser = playwright.chromium.launch()
        teacher = browser.new_page(viewport={"width": 768, "height": 900})
        teacher.goto(f"{base}/admin/login")
        teacher.get_by_label("Tên đăng nhập").fill(os.environ["ATLAS_BROWSER_TEST_USER"])
        teacher.get_by_label("Mật khẩu").fill(os.environ["ATLAS_BROWSER_TEST_PASSWORD"])
        teacher.get_by_role("button", name="Đăng nhập", exact=True).click()
        teacher.wait_for_url("**/admin")

        teacher.get_by_role("link", name="Nhập TXT").click()
        teacher.get_by_label("Tiêu đề đề thi").fill(title)
        teacher.get_by_role("button", name="Dùng mẫu").click()
        teacher.get_by_role("button", name="Phân tích và xem trước").click()
        expect(teacher.get_by_text("1/1 câu hợp lệ")).to_be_visible()
        teacher.get_by_role("button", name="Lưu nháp").click()
        teacher.get_by_role("button", name="Gửi duyệt").click()
        teacher.get_by_role("link", name="Đã gửi · Mở hàng chờ duyệt").click()
        teacher.get_by_role("link", name=title, exact=True).click()
        teacher.get_by_role("button", name="Duyệt và xuất bản").click()
        expect(teacher.get_by_role("dialog", name="Chia sẻ đề thi")).to_be_visible()
        expect(teacher.locator("dialog svg title")).to_have_text("Mã QR của đề thi")
        link = teacher.get_by_label("Liên kết đề thi").input_value()
        assert link.startswith(f"{base}/q/")

        mobile = {"width": 360, "height": 900}
        context = browser.new_context(viewport=mobile)
        student = context.new_page()
        student.goto(base)
        expect(student.get_by_role("heading", name=title, exact=True)).to_be_visible()
        student.goto(link)
        student.get_by_role("button", name="Bắt đầu làm bài").click()
        student.get_by_label("Tên hiển thị").fill(participant_name)
        student.get_by_role("button", name="Vào làm bài").click()
        student.wait_for_url("**/exam/*")
        outsider = browser.new_page()
        assert outsider.goto(student.url).status == 404

        option = student.get_by_role("radio", name=re.compile(r"B\s*4"))
        expect(option).to_be_enabled()
        context.set_offline(True)
        option.check()
        expect(student.get_by_text("Chưa đồng bộ", exact=True)).to_be_visible()
        context.set_offline(False)
        expect(student.get_by_text("Đã lưu", exact=True)).to_be_visible()
        student.reload()
        expect(option).to_be_checked()
        student.get_by_role("button", name="Kiểm tra đáp án").click()
        expect(student.get_by_text("Bạn trả lời đúng")).to_be_visible()
        expect(option).to_be_disabled()
        student.get_by_role("button", name="Nộp bài", exact=True).click()
        student.get_by_role("button", name="Xác nhận nộp", exact=True).click()
        student.wait_for_url("**/result/*")
        expect(student.get_by_text("10.00/10")).to_be_visible()
        assert outsider.goto(student.url).status == 404

        teacher.get_by_role("button", name="Đóng", exact=True).click()
        teacher.get_by_role("button", name="Đóng đề", exact=True).click()
        expect(teacher.get_by_role("button", name="Mở đề", exact=True)).to_be_visible()
        outsider.goto(link)
        expect(outsider.get_by_text("Đề thi đã đóng.")).to_be_visible()
        teacher.set_viewport_size(mobile)
        teacher.get_by_role("link", name="Đề thi", exact=True).click()
        entry = teacher.get_by_role("listitem").filter(has_text=title)
        entry.get_by_role("link", name="Kết quả").click()
        expect(teacher.get_by_role("cell", name=participant_name).first).to_be_visible()
        assert teacher.evaluate("document.documentElement.scrollWidth <= window.innerWidth")
        teacher.get_by_role("button", name="Xếp hạng").click()
        expect(teacher.get_by_role("cell", name="10.00", exact=True).first).to_be_visible()
        teacher.get_by_role("button", name="Kết quả", exact=True).click()
        teacher.get_by_role("link", name="Xem bài").click()
        teacher.get_by_role("button", name="Sai", exact=True).click()
        expect(teacher.get_by_text("Không có câu hỏi phù hợp.")).to_be_visible()
        teacher.get_by_role("button", name="Đúng", exact=True).click()
        expect(teacher.get_by_role("heading", name="Câu 1 · Đúng")).to_be_visible()
        browser.close()
    print("Chromium verified import, publish, QR, private attempts, offline sync, scoring and monitoring.")


if __name__ == "__main__":
    main()
