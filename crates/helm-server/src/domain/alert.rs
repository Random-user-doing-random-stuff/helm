//! Alert rule evaluation. Pure-function, called from the bus consumer.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleEval {
    pub metric: String,
    pub operator: String,
    pub threshold: f64,
    pub value: f64,
}

pub fn fires(eval: &RuleEval) -> bool {
    match eval.operator.as_str() {
        ">" => eval.value > eval.threshold,
        ">=" => eval.value >= eval.threshold,
        "<" => eval.value < eval.threshold,
        "<=" => eval.value <= eval.threshold,
        "==" => (eval.value - eval.threshold).abs() < f64::EPSILON,
        _ => false,
    }
}
