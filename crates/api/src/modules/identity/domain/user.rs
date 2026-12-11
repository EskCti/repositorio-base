use chrono::{DateTime, Utc};
use shared_kernel::{DomainErrors, DomainResult, Entity, EntityId};

use super::ports::PasswordHasher;
use super::value_objects::{Email, PasswordHash, RawPassword, Role, UserId, UserName, UserStatus};

/// Aggregate root do BC-03 Identity.
///
/// Invariantes:
/// - **RN-007** — nunca guarda `RawPassword`; apenas `PasswordHash`.
/// - **RN-006** — `assign_role` é chamado apenas após autorização de admin
///   (a decisão de autorização vive em `RbacPolicy`/use case).
#[derive(Debug, Clone)]
pub struct User {
    id: UserId,
    name: UserName,
    email: Email,
    password_hash: PasswordHash,
    role: Role,
    status: UserStatus,
    created_at: DateTime<Utc>,
}

impl User {
    /// Cria um usuário ativo com a senha já convertida em hash (RN-007).
    pub fn register(
        id: UserId,
        name: UserName,
        email: Email,
        raw_password: &RawPassword,
        hasher: &dyn PasswordHasher,
        role: Role,
    ) -> DomainResult<Self> {
        let password_hash = hasher.hash(raw_password)?;
        Ok(Self {
            id,
            name,
            email,
            password_hash,
            role,
            status: UserStatus::Active,
            created_at: Utc::now(),
        })
    }

    /// Reconstitui o aggregate a partir da persistência (sem re-hashear).
    pub fn restore(
        id: UserId,
        name: UserName,
        email: Email,
        password_hash: PasswordHash,
        role: Role,
        status: UserStatus,
        created_at: DateTime<Utc>,
    ) -> Self {
        Self {
            id,
            name,
            email,
            password_hash,
            role,
            status,
            created_at,
        }
    }

    /// Troca a senha validando a senha atual e re-hasheando a nova (RN-007).
    pub fn change_password(
        &mut self,
        current: &RawPassword,
        new_password: &RawPassword,
        hasher: &dyn PasswordHasher,
    ) -> DomainResult<()> {
        if !hasher.verify(current, &self.password_hash)? {
            return Err(DomainErrors::single("current password is incorrect"));
        }
        self.password_hash = hasher.hash(new_password)?;
        Ok(())
    }

    /// Atualiza nome e e-mail (a unicidade do e-mail é garantida pelo use case).
    pub fn update_profile(&mut self, name: UserName, email: Email) {
        self.name = name;
        self.email = email;
    }

    pub fn assign_role(&mut self, role: Role) {
        self.role = role;
    }

    pub fn deactivate(&mut self) {
        self.status = UserStatus::Inactive;
    }

    pub fn activate(&mut self) {
        self.status = UserStatus::Active;
    }

    pub fn id(&self) -> &UserId {
        &self.id
    }

    pub fn name(&self) -> &UserName {
        &self.name
    }

    pub fn email(&self) -> &Email {
        &self.email
    }

    pub fn password_hash(&self) -> &PasswordHash {
        &self.password_hash
    }

    pub fn role(&self) -> Role {
        self.role
    }

    pub fn status(&self) -> UserStatus {
        self.status
    }

    pub fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }
}

impl Entity for User {
    fn id(&self) -> &EntityId {
        self.id.as_uuid()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FakeHasher;

    impl PasswordHasher for FakeHasher {
        fn hash(&self, password: &RawPassword) -> DomainResult<PasswordHash> {
            PasswordHash::new(format!("hashed:{}", password.expose_secret()))
        }

        fn verify(&self, password: &RawPassword, hash: &PasswordHash) -> DomainResult<bool> {
            Ok(hash.as_str() == format!("hashed:{}", password.expose_secret()))
        }
    }

    fn build_user() -> User {
        User::register(
            UserId::new_v4(),
            UserName::try_new("Ana Silva").unwrap(),
            Email::try_new("ana@example.com").unwrap(),
            &RawPassword::try_new("password123").unwrap(),
            &FakeHasher,
            Role::Member,
        )
        .unwrap()
    }

    #[test]
    fn register_hashes_password_and_starts_active() {
        let user = build_user();
        assert_eq!(user.role(), Role::Member);
        assert_eq!(user.status(), UserStatus::Active);
        assert_eq!(user.password_hash().as_str(), "hashed:password123");
        assert_ne!(user.password_hash().as_str(), "password123");
    }

    #[test]
    fn register_propagates_hasher_errors() {
        struct BrokenHasher;
        impl PasswordHasher for BrokenHasher {
            fn hash(&self, _: &RawPassword) -> DomainResult<PasswordHash> {
                Err(DomainErrors::single("hash failed"))
            }
            fn verify(&self, _: &RawPassword, _: &PasswordHash) -> DomainResult<bool> {
                Ok(false)
            }
        }

        let result = User::register(
            UserId::new_v4(),
            UserName::try_new("Ana").unwrap(),
            Email::try_new("ana@example.com").unwrap(),
            &RawPassword::try_new("password123").unwrap(),
            &BrokenHasher,
            Role::Member,
        );
        assert!(result.is_err());
    }

    #[test]
    fn change_password_requires_matching_current_password() {
        let mut user = build_user();
        let new_password = RawPassword::try_new("newpassword123").unwrap();

        let wrong = user.change_password(
            &RawPassword::try_new("wrongpass").unwrap(),
            &new_password,
            &FakeHasher,
        );
        assert!(wrong.is_err());

        user.change_password(
            &RawPassword::try_new("password123").unwrap(),
            &new_password,
            &FakeHasher,
        )
        .unwrap();
        assert_eq!(user.password_hash().as_str(), "hashed:newpassword123");
    }

    #[test]
    fn change_password_propagates_verify_errors() {
        struct BrokenVerify;
        impl PasswordHasher for BrokenVerify {
            fn hash(&self, _: &RawPassword) -> DomainResult<PasswordHash> {
                PasswordHash::new("hash")
            }
            fn verify(&self, _: &RawPassword, _: &PasswordHash) -> DomainResult<bool> {
                Err(DomainErrors::single("verify failed"))
            }
        }

        let mut user = build_user();
        let result = user.change_password(
            &RawPassword::try_new("password123").unwrap(),
            &RawPassword::try_new("newpassword123").unwrap(),
            &BrokenVerify,
        );
        assert!(result.is_err());
    }

    #[test]
    fn role_and_status_transitions() {
        let mut user = build_user();
        user.assign_role(Role::Admin);
        assert_eq!(user.role(), Role::Admin);

        user.deactivate();
        assert_eq!(user.status(), UserStatus::Inactive);
        user.activate();
        assert_eq!(user.status(), UserStatus::Active);
    }

    #[test]
    fn update_profile_replaces_name_and_email() {
        let mut user = build_user();
        user.update_profile(
            UserName::try_new("Ana Souza").unwrap(),
            Email::try_new("ana.souza@example.com").unwrap(),
        );
        assert_eq!(user.name().as_str(), "Ana Souza");
        assert_eq!(user.email().as_str(), "ana.souza@example.com");
    }

    #[test]
    fn entity_trait_exposes_uuid() {
        let user = build_user();
        assert_eq!(user.id(), &user.id);
        assert_eq!(user.id().as_uuid(), Entity::id(&user));
    }
}
