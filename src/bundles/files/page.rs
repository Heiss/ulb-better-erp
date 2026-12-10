//! The web doors of the bundle `files`: the list of a space's files with
//! the upload form, and the download. They call the same functions as the
//! commands.

use std::collections::BTreeMap;

use laravel::auth::Authenticate;
use laravel::http::{Download, UploadedFile};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use ulb_bundle_files::{self as rules, Origin, Sort};

use super::{KEY, SpaceFile, download, list, may_upload, upload};
use crate::models::User;
use crate::registry::{Call, SpaceFuture, SpaceOf, ViewParam, Views};
use crate::spaces::require_visible;

inventory::submit! {
    Views {
        bundle: KEY,
        prefix: "/files",
        routes: |route| {
            route.middleware(Authenticate).group(|route| {
                route.get("/spaces/{space_id}", index);
                route.post("/spaces/{space_id}", store);
                route.get("/spaces/{space_id}/{file_id}", show);
            });
        },
        params: &[ViewParam { name: "file_id", space: SpaceOf::Object(space_of_file) }],
    }
}

/// The space of the file the route addresses; `404` for an unknown file or
/// one whose space the caller may not see.
fn space_of_file(call: &Call) -> SpaceFuture<'_> {
    Box::pin(async move {
        let file = SpaceFile::find(call.id("file_id")?).await?.or_abort(404)?;
        require_visible(call.user.id, file.space_id).await?;
        Ok(Some(file.space_id))
    })
}

#[laravel::query]
pub struct ListQuery {
    pub sort: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewFile {
    #[validate(required, max_kilobytes(10240))]
    pub file: UploadedFile,
}

/// Message after an upload.
pub const UPLOADED: &str = "Die Datei ist hochgeladen.";

fn id_of(params: &BTreeMap<String, String>, name: &str) -> laravel::Result<u64> {
    params.get(name).and_then(|raw| raw.parse().ok()).or_abort(404)
}

async fn index(
    Authenticated(user): Authenticated<User>,
    Params(params): Params<BTreeMap<String, String>>,
    Query(query): Query<ListQuery>,
) -> laravel::Result<Page> {
    let space_id = id_of(&params, "space_id")?;
    let space = require_visible(user.id, space_id).await?;
    let sort = Sort::parse(query.sort.as_deref());
    let files = list(user.id, space.id, sort).await?;
    let can_upload = may_upload(user.id, &space).await?;
    let sorts: Vec<&str> = Sort::ALL.iter().map(|sort| sort.key()).collect();
    Ok(inertia::render(
        "files/Index",
        props! {
            space => serde_json::json!({ "id": space.id, "name": space.name, "class": space.class }),
            files => files,
            sort => sort.key(),
            sorts => sorts,
            can_upload => can_upload,
            max_bytes => rules::MAX_BYTES,
        },
    ))
}

async fn store(
    Authenticated(user): Authenticated<User>,
    Params(params): Params<BTreeMap<String, String>>,
    Valid(input): Valid<NewFile>,
) -> laravel::Result<Redirect> {
    let space_id = id_of(&params, "space_id")?;
    let name = input.file.client_name().to_owned();
    let bytes = input.file.bytes().await?.to_vec();
    upload(user.id, space_id, &name, bytes, Origin::Upload).await?;
    Ok(Redirect::back().with("status", UPLOADED))
}

/// The download: always an attachment, never shown on the platform's own
/// origin, and never sniffed by the browser.
async fn show(
    Authenticated(user): Authenticated<User>,
    Params(params): Params<BTreeMap<String, String>>,
) -> laravel::Result<Response> {
    let (view, bytes) = download(user.id, id_of(&params, "space_id")?, id_of(&params, "file_id")?).await?;
    Ok(Download::new(view.name.clone(), bytes).into_response().with_headers([
        ("content-type", view.content_type.clone()),
        ("content-disposition", rules::disposition(&view.name)),
        ("x-content-type-options", "nosniff".to_owned()),
    ]))
}
