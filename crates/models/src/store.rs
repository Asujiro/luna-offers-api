use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum Store {
    Luna,
    Ubisoft,
    Gog,
    Ea,
    Epic,
    #[serde(other)]
    Other,
}