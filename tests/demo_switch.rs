//! Quick switch between demo accounts (okf/ops/preview.md): only where
//! local accounts are on; elsewhere no route and no list.

use app::identity::account::AccountKind;
use app::models::User;
use laravel::model::{create, update};
use laravel::testing::prelude::*;

use std::sync::OnceLock;

/// Random per run, so no password is written in the code (CodeQL).
fn password() -> &'static str {
    static PASSWORD: OnceLock<String> = OnceLock::new();
    PASSWORD.get_or_init(|| laravel::str::random(24))
}

fn local_accounts() -> Application {
    app::testing::configure()
        .with_env("AUTH_LOCAL_ACCOUNTS", "true")
        .create()
}

fn without_local_accounts() -> Application {
    app::testing::configure()
        .with_env("AUTH_LOCAL_ACCOUNTS", "false")
        .create()
}

async fn local(kind: AccountKind) -> laravel::Result<User> {
    create!(User::factory().of_kind(kind) { password: password() }).await
}

#[laravel::test(app = local_accounts)]
async fn a_guest_switches_to_an_account_with_one_click(app: Application) -> laravel::Result<()> {
    let user = local(AccountKind::Staff).await?;

    app.post("/demo/switch")
        .form([("account", user.id.to_string())])
        .await
        .assert_redirect_to("/")
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test(app = local_accounts)]
async fn a_signed_in_account_switches_to_another(app: Application) -> laravel::Result<()> {
    let first = local(AccountKind::Staff).await?;
    let second = local(AccountKind::Staff).await?;

    app.post("/demo/switch")
        .acting_as(&first)
        .form([("account", second.id.to_string())])
        .await
        .assert_redirect_to("/")
        .assert_authenticated_as(&second);

    Ok(())
}

#[laravel::test(app = local_accounts)]
async fn the_shell_lists_exactly_the_accounts_that_may_sign_in_locally(app: Application) -> laravel::Result<()> {
    let staff = local(AccountKind::Staff).await?;
    let mut disabled = local(AccountKind::Staff).await?;
    update!(disabled {
        disabled_at: laravel::now()
    })
    .await?;
    let requester = local(AccountKind::Requester).await?;
    let without_password = create!(User::factory().of_kind(AccountKind::Staff) { password: None }).await?;

    let response = app.get("/login").await;
    let page = response.assert_ok().assert_inertia();
    let accounts = page.prop("demoAccounts").expect("demoAccounts").clone();
    let ids: Vec<u64> = accounts
        .as_array()
        .expect("a list")
        .iter()
        .map(|account| account["id"].as_u64().expect("id"))
        .collect();
    assert!(ids.contains(&staff.id), "a staff account is not offered");
    for refused in [&disabled, &requester, &without_password] {
        // Fixed messages only: the list holds e-mail addresses (CodeQL "cleartext logging").
        assert!(
            !ids.contains(&refused.id),
            "an account that may not sign in locally is offered"
        );
        app.post("/demo/switch")
            .form([("account", refused.id.to_string())])
            .await
            .assert_not_found()
            .assert_guest();
    }

    Ok(())
}

#[laravel::test(app = without_local_accounts)]
async fn without_local_accounts_there_is_no_switch_and_no_list(app: Application) -> laravel::Result<()> {
    let user = local(AccountKind::Staff).await?;

    app.post("/demo/switch")
        .form([("account", user.id.to_string())])
        .await
        .assert_not_found()
        .assert_guest();
    let page = app.get("/").acting_as(&user).await;
    let page = page.assert_ok().assert_inertia();
    assert!(
        page.prop("demoAccounts").is_none_or(serde_json::Value::is_null),
        "a production-like instance offers accounts to switch to"
    );

    Ok(())
}
