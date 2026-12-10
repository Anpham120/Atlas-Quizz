"""Exercise the teacher and participant workflow against a disposable Atlas database."""

import os
import re
from urllib.parse import urlparse
from uuid import uuid4

from playwright.sync_api import expect, sync_playwright


def assert_responsive(page, *, centered=None, mobile_action=None):
    original_viewport = page.viewport_size
    for width, height in [(320, 568), (390, 844), (667, 375), (768, 1024), (1280, 800)]:
        page.set_viewport_size({"width": width, "height": height})
        assert page.evaluate(
            "async () => { await document.fonts.ready; return document.documentElement.scrollWidth <= innerWidth; }"
        ), f"Page overflows at {width} × {height}: {page.url}"
        if centered is not None:
            box = centered.bounding_box()
            assert box and abs(box["x"] + box["width"] / 2 - width / 2) <= 1
        if mobile_action is not None and width < 1024:
            box = mobile_action.bounding_box()
            assert box and box["height"] >= 44 and box["y"] + box["height"] <= height
    page.set_viewport_size(original_viewport)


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
        source = teacher.get_by_label("Nội dung TXT")
        source.fill(source.input_value().rstrip() + "\n\nCâu 2: Tính 3 + 3.\nA. 5\n*B. 6\nC. 7\nD. 8\nGiải thích: Cộng hai số 3.")
        teacher.get_by_role("button", name="Phân tích và xem trước").click()
        expect(teacher.get_by_text("2/2 câu hợp lệ")).to_be_visible()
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
        assert_responsive(student)
        search = student.get_by_role("searchbox", name="Tìm đề thi")
        search.fill(f"Không có đề {uuid4().hex}")
        student.get_by_role("search").get_by_role("button", name="Tìm", exact=True).click()
        expect(student.get_by_text("Không tìm thấy đề thi phù hợp.")).to_be_visible()
        search.fill(title)
        search.press("Enter")
        expect(student.get_by_role("heading", name=title, exact=True)).to_be_visible()
        student.goto(link)
        card = student.get_by_role("region", name=title)
        expect(card).to_be_visible()
        assert_responsive(student, centered=card)
        student.get_by_role("button", name="Bắt đầu làm bài").click()
        assert_responsive(student, centered=card)
        student.get_by_label("Tên hiển thị").fill(participant_name)
        student.get_by_role("button", name="Vào làm bài").click()
        student.wait_for_url("**/exam/*")
        outsider = browser.new_page()
        assert outsider.goto(student.url).status == 404

        submit = student.get_by_role("button", name="Nộp bài", exact=True)
        expect(submit).to_be_enabled()
        assert_responsive(student, mobile_action=submit)
        student.set_viewport_size({"width": 320, "height": 568})
        submit.click()
        dialog = student.get_by_role("dialog", name="Bạn có chắc chắn muốn nộp bài?")
        expect(dialog).to_contain_text("Còn 2 câu chưa chọn.")
        expect(dialog.get_by_role("button", name="Xác nhận nộp")).to_be_in_viewport()
        expect(dialog.get_by_role("button", name="Tiếp tục làm")).to_be_in_viewport()
        student.get_by_role("button", name="Tiếp tục làm").click()
        student.set_viewport_size(mobile)
        expect(dialog).not_to_be_visible()
        expect(student.get_by_role("button", name="Đánh dấu xem lại", exact=True)).to_have_count(0)
        for label in ("Kiểm tra đáp án", "Câu trước", "Câu sau"):
            expect(student.get_by_role("button", name=label, exact=True)).to_have_count(0)

        option = student.get_by_role("radio", name=re.compile(r"B\s*4"))
        expect(option).to_be_enabled()
        context.set_offline(True)
        option.check()
        expect(student.get_by_text("Chưa đồng bộ", exact=True)).to_be_visible()
        expect(student.get_by_role("heading", name="Câu 1/2")).to_be_visible()
        context.set_offline(False)
        expect(student.get_by_text("Đã lưu", exact=True)).to_be_visible()
        expect(option.locator("..")).to_have_class(re.compile(r"\bbg-green-200\b"))
        expect(student.get_by_text(re.compile(r"^Chuyển sang câu 2 sau \d giây$"))).to_be_visible()
        expect(student.get_by_role("heading", name="Câu 2/2")).to_be_focused()
        expect(student.get_by_role("button", name="Câu 2, đang làm", exact=True)).to_be_visible()
        student.get_by_role("button", name="Câu 1, trả lời đúng", exact=True).click()
        expect(student.get_by_role("heading", name="Câu 1/2")).to_be_focused()
        expect(student.get_by_text("Đang xem lại", exact=True)).to_be_visible()
        resume = student.get_by_role("button", name="Về câu đang làm, câu 2", exact=True)
        expect(resume).to_be_in_viewport()
        resume.click()
        expect(student.get_by_role("heading", name="Câu 2/2")).to_be_focused()
        expect(resume).to_have_count(0)
        student.get_by_role("button", name="Câu 1, trả lời đúng", exact=True).click()
        exam_url = student.url
        student.close()
        student = context.new_page()
        student.goto(link)
        expect(student.get_by_role("button", name="Bắt đầu lượt mới")).to_be_visible()
        student.get_by_role("link", name="Tiếp tục làm bài").click()
        expect(student).to_have_url(exam_url)
        option = student.get_by_role("radio", name=re.compile(r"B\s*4"))
        expect(option).to_be_checked()
        expect(option.locator("..")).to_have_class(re.compile(r"\bbg-green-200\b"))
        expect(student.locator(".bg-orange-100").get_by_text("Cộng hai số 2.", exact=True)).to_be_visible()
        expect(student.get_by_text("Bạn trả lời đúng", exact=True)).to_have_count(0)
        expect(option).to_be_disabled()
        student.get_by_role("button", name="Về câu đang làm, câu 2", exact=True).click()
        expect(student.locator("section").get_by_text("Đang làm", exact=True)).to_be_visible()
        last_option = student.get_by_role("radio", name=re.compile(r"B\s*6"))
        last_option.check()
        expect(last_option.locator("..")).to_have_class(re.compile(r"\bbg-green-200\b"))
        expect(student.get_by_role("heading", name="Câu 2/2")).to_be_visible()
        student.get_by_role("button", name="Nộp bài", exact=True).click()
        student.wait_for_url("**/result/*")
        expect(student.get_by_text("10.00/10")).to_be_visible()
        expect(student.get_by_text("2/2 câu đã trả lời", exact=False)).to_be_visible()
        assert_responsive(student)
        assert outsider.goto(student.url).status == 404
        podium = student.get_by_role("region", name="Bảng xếp hạng")
        expect(podium.get_by_text("Bạn", exact=True)).to_be_visible()
        podium.get_by_role("link", name="Xem toàn bộ bảng xếp hạng").click()
        student.wait_for_url("**/leaderboard")
        expect(student.get_by_role("heading", name="Bảng xếp hạng")).to_be_visible()
        assert_responsive(student)
        assert outsider.goto(student.url).status == 404
        student.get_by_role("link", name="Về kết quả").click()
        expect(student.get_by_role("heading", name="Kết quả", exact=True)).to_be_visible()
        result_url = student.url
        student.goto(link)
        student.get_by_role("link", name="Xem kết quả gần nhất").click()
        expect(student).to_have_url(result_url)

        outsider.goto(link)
        expect(outsider.get_by_role("link", name="Xem kết quả gần nhất")).to_have_count(0)
        outsider.get_by_role("button", name="Bắt đầu làm bài").click()
        outsider.get_by_label("Tên hiển thị").fill("Thí sinh chọn sai")
        outsider.get_by_role("button", name="Vào làm bài").click()
        outsider.wait_for_url("**/exam/*")
        countdown = outsider.get_by_role("switch", name=re.compile(r"^Đếm ngược chuyển câu"))
        expect(countdown).to_be_checked()
        outsider.get_by_text("Đếm ngược chuyển câu", exact=True).click()
        expect(countdown).not_to_be_checked()
        wrong_answer = outsider.get_by_role("radio", name=re.compile(r"A\s*3"))
        wrong_answer.check()
        wrong_question = outsider.get_by_role("button", name="Câu 1, trả lời sai", exact=True)
        expect(wrong_question).to_have_class(re.compile(r"\bbg-red-200\b"))
        expect(outsider.get_by_role("heading", name="Câu 2/2")).to_be_focused(timeout=2000)
        wrong_question.click()
        expect(wrong_answer.locator("..")).to_have_class(re.compile(r"\bbg-red-200\b"))
        expect(outsider.get_by_text("Bạn trả lời sai", exact=True)).to_have_count(0)
        outsider.reload()
        expect(wrong_question).to_have_class(re.compile(r"\bbg-red-200\b"))
        expect(countdown).not_to_be_checked()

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
    print("Chromium verified responsive exam pages, offline sync, scoring, import, publishing and monitoring.")


if __name__ == "__main__":
    main()
