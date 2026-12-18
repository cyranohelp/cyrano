/// The deployment's settings, read once from the environment at cold start.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RelayConfiguration {
    /// The DynamoDB table of the server's state.
    pub(crate) table_name: String,
    /// The stage's URL of API Gateway's Management API.
    pub(crate) callback_url: String,
}

impl RelayConfiguration {
    pub(crate) fn from_environment() -> Result<Self, String> {
        Self::from_variables(|name| std::env::var(name).ok())
    }

    /// Reads each variable with `variable`, which gives `None` for an unset
    /// one.
    fn from_variables(variable: impl Fn(&str) -> Option<String>) -> Result<Self, String> {
        let required = |name: &str| {
            variable(name)
                .map(|value| value.trim().to_owned())
                .filter(|value| !value.is_empty())
                .ok_or_else(|| format!("the environment variable {name} is not set"))
        };
        Ok(Self {
            table_name: required("CYRANO_RELAY_SERVER_TABLE_NAME")?,
            callback_url: required("CYRANO_RELAY_SERVER_CALLBACK_URL")?,
        })
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    #[test]
    fn a_complete_environment_gives_the_configuration() {
        // Setup SUT
        let variables = HashMap::from([
            ("CYRANO_RELAY_SERVER_TABLE_NAME", "cyrano-production-relay-server"),
            ("CYRANO_RELAY_SERVER_CALLBACK_URL", "https://abcdef1234.execute-api.eu-north-1.amazonaws.com/production"),
        ]);

        // Exercise
        let configuration =
            RelayConfiguration::from_variables(|name| variables.get(name).map(|value| value.to_string()));

        // Verify
        assert_eq!(
            configuration,
            Ok(RelayConfiguration {
                table_name: "cyrano-production-relay-server".to_owned(),
                callback_url: "https://abcdef1234.execute-api.eu-north-1.amazonaws.com/production".to_owned(),
            })
        );
    }

    #[test]
    fn a_missing_variable_is_an_error_that_names_it() {
        // Setup SUT
        let variables = HashMap::from([(
            "CYRANO_RELAY_SERVER_CALLBACK_URL",
            "https://abcdef1234.execute-api.eu-north-1.amazonaws.com/production",
        )]);

        // Exercise
        let configuration =
            RelayConfiguration::from_variables(|name| variables.get(name).map(|value| value.to_string()));

        // Verify
        assert_eq!(configuration, Err("the environment variable CYRANO_RELAY_SERVER_TABLE_NAME is not set".to_owned()));
    }
}
