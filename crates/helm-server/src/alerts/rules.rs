use sqlx::PgPool;
use uuid::Uuid;

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct Rule {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub name: String,
    pub metric: String,
    pub operator: String,
    pub threshold: f64,
    pub window_seconds: i32,
    pub severity: String,
}

impl Rule {
    pub fn predicate_holds(&self, value: f64) -> bool {
        match self.operator.as_str() {
            ">" => value > self.threshold,
            ">=" => value >= self.threshold,
            "<" => value < self.threshold,
            "<=" => value <= self.threshold,
            "==" => (value - self.threshold).abs() < f64::EPSILON,
            _ => false,
        }
    }
}

pub async fn load(pool: &PgPool) -> sqlx::Result<Vec<Rule>> {
    sqlx::query_as::<_, Rule>(
        r#"SELECT id, tenant_id, name, metric, operator,
                  threshold, window_seconds, severity::text AS severity
             FROM helm.alert_rules
            WHERE enabled = true"#,
    )
    .fetch_all(pool)
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rule(op: &str, threshold: f64) -> Rule {
        Rule {
            id: Uuid::new_v4(),
            tenant_id: Uuid::new_v4(),
            name: "test".into(),
            metric: "cpu_pct".into(),
            operator: op.into(),
            threshold,
            window_seconds: 60,
            severity: "warn".into(),
        }
    }

    #[test]
    fn gt_predicate() {
        let r = rule(">", 90.0);
        assert!(r.predicate_holds(91.0));
        assert!(!r.predicate_holds(90.0));
        assert!(!r.predicate_holds(80.0));
    }

    #[test]
    fn gte_includes_boundary() {
        let r = rule(">=", 90.0);
        assert!(r.predicate_holds(90.0));
        assert!(r.predicate_holds(91.0));
        assert!(!r.predicate_holds(89.9));
    }

    #[test]
    fn lt_and_lte_match_their_semantics() {
        let lt = rule("<", 10.0);
        assert!(lt.predicate_holds(9.0));
        assert!(!lt.predicate_holds(10.0));

        let lte = rule("<=", 10.0);
        assert!(lte.predicate_holds(10.0));
        assert!(!lte.predicate_holds(10.001));
    }

    #[test]
    fn eq_uses_epsilon_comparison() {
        let eq = rule("==", 50.0);
        assert!(eq.predicate_holds(50.0));
        assert!(!eq.predicate_holds(49.999));
    }

    #[test]
    fn unknown_operator_never_fires() {
        // Safer to never fire than to misfire on a typo'd rule.
        let r = rule("=>", 50.0);
        assert!(!r.predicate_holds(50.0));
        assert!(!r.predicate_holds(100.0));
    }
}
