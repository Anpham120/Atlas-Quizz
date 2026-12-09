use laravel::console::{Console, command};

use crate::actions::identity;

/// Tạo tài khoản giáo viên duy nhất.
#[command("atlas:teacher")]
pub async fn create(console: &mut Console) -> laravel::Result<u8> {
    let username = console.ask("Tên đăng nhập").required(true).await?;
    let Some(password) = confirmed_password(console).await? else {
        return Ok(1);
    };
    if !identity::bootstrap(&username, password).await? {
        console.error("Tài khoản giáo viên đã tồn tại.");
        return Ok(1);
    }

    console.success("Đã tạo tài khoản giáo viên.");
    Ok(0)
}

/// Đổi mật khẩu và thu hồi các phiên đăng nhập giáo viên.
#[command("atlas:teacher-password")]
pub async fn change_password(console: &mut Console) -> laravel::Result<u8> {
    let Some(password) = confirmed_password(console).await? else {
        return Ok(1);
    };
    if !identity::change_password(password).await? {
        console.error("Hãy tạo tài khoản giáo viên bằng lệnh atlas:teacher.");
        return Ok(1);
    }

    console.success("Đã đổi mật khẩu giáo viên và thu hồi các phiên đăng nhập.");
    Ok(0)
}

async fn confirmed_password(console: &mut Console) -> laravel::Result<Option<String>> {
    let password = console.password("Mật khẩu").required(true).await?;
    let confirmation = console.password("Nhập lại mật khẩu").required(true).await?;
    if password != confirmation {
        console.error("Mật khẩu nhập lại không khớp.");
        return Ok(None);
    }
    Ok(Some(password))
}
