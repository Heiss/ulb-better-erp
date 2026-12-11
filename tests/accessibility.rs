//! The statement on accessibility (#240): a page for guests and for
//! signed-in people, so a barrier can be reported before signing in.

use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_and_signed_in_people_see_the_statement(app: Application) {
    app.get("/barrierefreiheit")
        .await
        .assert_ok()
        .assert_inertia()
        .component("accessibility/Statement");
    let user = User::factory().create().await.unwrap();
    app.get("/barrierefreiheit")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("accessibility/Statement");
}
