use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::{config::imports::ImportLimits, imports};

#[laravel::input]
#[validate(authenticated)]
pub struct TextImport {
    text: String,
}

pub async fn create() -> Page {
    let limits = laravel::config().section::<ImportLimits>().safe();
    inertia::render("Admin/Import", props! { limits }).with_header("Cache-Control", "private, no-store")
}

pub async fn preview(Valid(input): Valid<TextImport>) -> laravel::Result<Json<imports::Preview>> {
    Ok(Json(imports::preview_text(input.text).await?))
}
