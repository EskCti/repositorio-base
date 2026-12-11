use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use shared_kernel::{DomainErrors, DomainResult};

use crate::modules::identity::domain::ports::{Claims, IssuedToken, TokenIssuer};
use crate::modules::identity::domain::User;

/// Implementação de `TokenIssuer` com JWT HS256 (DEC-010).
pub struct JwtTokenIssuer {
    secret: Vec<u8>,
    ttl_minutes: i64,
}

impl JwtTokenIssuer {
    pub fn new(secret: impl Into<String>, ttl_minutes: i64) -> Self {
        Self {
            secret: secret.into().into_bytes(),
            ttl_minutes,
        }
    }
}

impl TokenIssuer for JwtTokenIssuer {
    fn issue(&self, user: &User) -> DomainResult<IssuedToken> {
        let exp = (Utc::now() + Duration::minutes(self.ttl_minutes)).timestamp();
        let claims = Claims {
            sub: *user.id().as_uuid(),
            role: user.role(),
            exp,
        };
        let token = encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(&self.secret),
        )
        .map_err(|_| DomainErrors::single("failed to issue token"))?;
        Ok(IssuedToken {
            token,
            expires_in: self.ttl_minutes * 60,
        })
    }

    fn validate(&self, token: &str) -> DomainResult<Claims> {
        let data = decode::<Claims>(
            token,
            &DecodingKey::from_secret(&self.secret),
            &Validation::default(),
        )
        .map_err(|_| DomainErrors::single("invalid or expired token"))?;
        Ok(data.claims)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::identity::domain::{
        Email, PasswordHash, Role, UserId, UserName, UserStatus,
    };

    fn sample_user(role: Role) -> User {
        User::restore(
            UserId::new_v4(),
            UserName::try_new("Ana Silva").unwrap(),
            Email::try_new("ana@example.com").unwrap(),
            PasswordHash::new("hash").unwrap(),
            role,
            UserStatus::Active,
            Utc::now(),
        )
    }

    #[test]
    fn issues_and_validates_token_roundtrip() {
        let issuer = JwtTokenIssuer::new("test-secret-value-with-enough-length", 60);
        let user = sample_user(Role::Admin);

        let issued = issuer.issue(&user).unwrap();
        assert_eq!(issued.expires_in, 3600);

        let claims = issuer.validate(&issued.token).unwrap();
        assert_eq!(claims.sub, *user.id().as_uuid());
        assert_eq!(claims.role, Role::Admin);
        assert!(claims.exp > Utc::now().timestamp());
    }

    #[test]
    fn rejects_tokens_signed_with_another_secret() {
        let issuer = JwtTokenIssuer::new("secret-one-secret-one-secret-one", 60);
        let other = JwtTokenIssuer::new("secret-two-secret-two-secret-two", 60);
        let token = issuer.issue(&sample_user(Role::Member)).unwrap().token;

        assert!(other.validate(&token).is_err());
    }

    #[test]
    fn rejects_malformed_token() {
        let issuer = JwtTokenIssuer::new("secret", 60);
        assert!(issuer.validate("not-a-jwt").is_err());
    }
}
