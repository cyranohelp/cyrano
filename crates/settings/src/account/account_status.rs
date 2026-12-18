use crate::AccountPlan;

/// The signed-in account, as the Account page shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccountStatus {
    pub email: String,
    pub plan: AccountPlan,
    /// What the plan allows this month, in micro-USD.
    pub allowance_micro_usd: u64,
    /// What the family has used this month, in micro-USD.
    pub usage_micro_usd: u64,
}

impl AccountStatus {
    /// The share of this month's allowance used, from 0 to 1.
    pub(crate) fn used_share(&self) -> f32 {
        if self.allowance_micro_usd == 0 {
            return 1.0;
        }
        (self.usage_micro_usd as f64 / self.allowance_micro_usd as f64).min(1.0) as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn usage_over_the_allowance_is_a_full_share() {
        // Setup SUT
        let account_status = AccountStatus {
            email: "maria@example.com".to_string(),
            plan: AccountPlan::Beta,
            allowance_micro_usd: 5_000_000,
            usage_micro_usd: 5_200_000,
        };

        // Exercise and verify
        assert_eq!(account_status.used_share(), 1.0);
    }

    #[test]
    fn a_quarter_of_the_allowance_used_is_a_quarter_share() {
        // Setup SUT
        let account_status = AccountStatus {
            email: "maria@example.com".to_string(),
            plan: AccountPlan::Beta,
            allowance_micro_usd: 4_000_000,
            usage_micro_usd: 1_000_000,
        };

        // Exercise and verify
        assert_eq!(account_status.used_share(), 0.25);
    }
}
