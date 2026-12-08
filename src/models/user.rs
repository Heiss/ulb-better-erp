use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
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
        })
    }

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }
}

/// Accounts of staff: intranet data of zone N [D] (`okf/architecture/zones.md`).
impl ulb_core::Classified for User {
    const CLASS: ulb_core::InformationClass = ulb_core::InformationClass::V2;
}

#[cfg(test)]
mod tests {
    use super::User;
    use ulb_core::{Definition, InformationClass, Zone};

    #[test]
    fn user_is_intranet_data_of_zone_n() {
        assert_eq!(Definition::of::<User>("users").check(Zone::N), Ok(InformationClass::V2));
    }
}
