use laravel::auth::social::Provider;
use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use ulb_core::identity::{self, AccountKind, SignInRefusal};

/// An account: staff, stakeholder or requester (okf/architecture/identity.md).
#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    /// Only local accounts have one; accounts of the identity provider and
    /// requesters have none.
    #[serde(skip)]
    pub password: Option<PasswordHash>,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    /// Stored name of an [`AccountKind`]; read it with [`User::account_kind`].
    #[serde(skip)]
    pub kind: String,
    #[serde(skip)]
    pub provider: Option<Provider>,
    #[serde(skip)]
    pub provider_id: Option<String>,
    #[serde(skip)]
    pub disabled_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl User {
    /// The account's kind; a damaged value reads as a requester.
    pub fn account_kind(&self) -> AccountKind {
        AccountKind::from_stored(&self.kind)
    }

    /// Whether the account may sign in, or stay signed in.
    pub fn may_sign_in(&self) -> Result<(), SignInRefusal> {
        identity::may_sign_in(self.account_kind(), self.disabled_at.is_some())
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
            kind: AccountKind::Staff.as_str(),
        })
    }

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }

    pub fn of_kind(self, kind: AccountKind) -> Self {
        self.state(move |user, _| user.kind(kind.as_str()))
    }

    pub fn disabled(self) -> Self {
        self.state(|user, _| user.disabled_at(laravel::now()))
    }
}
