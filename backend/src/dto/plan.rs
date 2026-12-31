use crate::dto::Validate;
use crate::engines::load::{BudgetPlan, CapacityResult, EngineDecision};
use crate::error::ApiResult;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

fn default_days() -> u32 {
    7
}

#[derive(Debug, Clone, Deserialize, Serialize, schemars::JsonSchema)]
pub struct PlanQuery {
    #[serde(default = "default_days")]
    pub days: u32,
}

impl Validate for PlanQuery {
    fn validate(&self) -> ApiResult<()> {
        // `days` viene limitato nell'intervallo 1..=30 dal servizio.
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct PlanDay {
    pub date: String,
    pub weekday: String,
    pub day_mode: String,
    pub breaking: bool,
    pub new_budget: HashMap<String, u32>,
    pub reviews_estimated: usize,
    pub load_minutes: f64,
    pub suggested_light_day: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct PlanResponse {
    pub date: String,
    pub capacity: CapacityResult,
    pub band_label: String,
    pub days: Vec<PlanDay>,
    pub decisions: Vec<EngineDecision>,
    pub explanations: Vec<EngineDecision>,
    pub day_mode: String,
    pub reviews_due: i64,
    pub overdue: i64,
    pub budget: BudgetPlan,
}
