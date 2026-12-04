use serde::Deserialize;
use thiserror::Error;

use crate::infrai_client::{InfraiClient, InfraiError};

#[derive(Debug, Deserialize)]
pub struct FlagValue {
    pub value: String,
}

#[derive(Debug, Deserialize)]
pub struct UserRecord {
    #[serde(rename = "user_id")]
    pub id: String,
    pub email: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PropertyWork {
    pub maintenance_request: String,
    pub tenant_document: String,
    pub inspection_reminder: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Assignment {
    pub user_id: String,
    pub email: String,
    pub bucket: String,
    pub work: PropertyWork,
}

#[derive(Debug, Error)]
pub enum AssignmentError {
    #[error(transparent)]
    Infrai(#[from] InfraiError),
    #[error("unexpected experiment bucket: {0}")]
    UnknownBucket(String),
}

pub async fn assign_property_work(
    client: &InfraiClient,
    user_id: &str,
    flag_key: &str,
) -> Result<Assignment, AssignmentError> {
    let flag: FlagValue = client.flag_value(flag_key).await?;
    let user: UserRecord = client.user(user_id).await?;
    let work = plan_for_bucket(&flag.value)?;

    Ok(Assignment {
        user_id: user.id,
        email: user.email,
        bucket: flag.value,
        work,
    })
}

pub fn plan_for_bucket(bucket: &str) -> Result<PropertyWork, AssignmentError> {
    match bucket {
        "control" => Ok(PropertyWork {
            maintenance_request: "queue for property manager".to_owned(),
            tenant_document: "request manual review".to_owned(),
            inspection_reminder: "send 48 hours before inspection".to_owned(),
        }),
        "guided" => Ok(PropertyWork {
            maintenance_request: "collect trade and access window".to_owned(),
            tenant_document: "request category and expiry date".to_owned(),
            inspection_reminder: "send 72 and 24 hours before inspection".to_owned(),
        }),
        other => Err(AssignmentError::UnknownBucket(other.to_owned())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn user_record_decodes_contract_user_id() {
        let user: UserRecord =
            serde_json::from_str(r#"{"user_id":"user_123","email":"manager@example.com"}"#)
                .expect("AuthUser response should decode");
        assert_eq!(user.id, "user_123");
    }

    #[test]
    fn guided_bucket_changes_all_three_property_actions() {
        let work = plan_for_bucket("guided").expect("guided is configured");

        assert_eq!(work.maintenance_request, "collect trade and access window");
        assert_eq!(work.tenant_document, "request category and expiry date");
        assert_eq!(
            work.inspection_reminder,
            "send 72 and 24 hours before inspection"
        );
    }
}
