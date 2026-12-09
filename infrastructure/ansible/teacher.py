#!/usr/bin/env python3
"""Respond once to each terminal prompt in the Atlas teacher command."""

import json
import sys

import pexpect


def main():
    credentials = json.load(sys.stdin)
    prompts = (
        ("Tên đăng nhập", credentials["username"]),
        ("Mật khẩu", credentials["password"]),
        ("Nhập lại mật khẩu", credentials["password"]),
    )
    executable, *arguments = sys.argv[1:]
    with pexpect.spawn(executable, arguments, encoding="utf-8", echo=False, timeout=60) as cli:
        # The terminal redraws prompt labels as the user types, so send each answer only once.
        for prompt, answer in prompts:
            cli.expect_exact(prompt)
            cli.sendline(answer)
        cli.expect_exact("Đã tạo tài khoản giáo viên.")
        cli.expect(pexpect.EOF)
        cli.close()
        if cli.exitstatus != 0:
            raise SystemExit(1)


if __name__ == "__main__":
    main()
