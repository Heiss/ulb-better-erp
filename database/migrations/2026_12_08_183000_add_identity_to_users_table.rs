use laravel::db::AnyTransaction;

// Accounts of the identity part of the core (okf/architecture/identity.md):
// a kind, an optional link to the identity provider, a password only for
// local accounts, and a switch to disable an account.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.string("password").nullable().change();
            table.string("kind").default("stakeholder");
            table.string("provider").nullable();
            table.string("provider_id").nullable();
            table.timestamp("disabled_at").nullable();

            table.unique(["provider", "provider_id"]);
        })
        .await
}
