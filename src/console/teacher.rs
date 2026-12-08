use laravel::console::{Console, command};

use crate::actions::identity;

/// Tạo tài khoản giáo viên duy nhất.
#[command("atlas:teacher")]
pub async fn create(console: &mut Console) -> laravel::Result<u8> {
    let username = console.ask("Tên đăng nhập").required(true).await?;
    let password = console.password("Mật khẩu").required(true).await?;
    let confirmation = console.password("Nhập lại mật khẩu").required(true).await?;
    if password != confirmation {
        console.error("Mật khẩu nhập lại không khớp.");
        return Ok(1);
    }
    if !identity::bootstrap(&username, password).await? {
        console.error("Tài khoản giáo viên đã tồn tại.");
        return Ok(1);
    }

    console.success("Đã tạo tài khoản giáo viên.");
    Ok(0)
}
