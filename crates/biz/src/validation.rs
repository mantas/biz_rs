use crate::{configuration::Configuration, error::Error};

/// Checks a configuration for mistakes the type system cannot rule out.
pub fn perform(configuration: &Configuration) -> Result<(), Error> {
    RULES.iter().try_for_each(|rule| rule.check(configuration))
}

struct Rule {
    message: &'static str,
    condition: fn(&Configuration) -> bool,
}

impl Rule {
    fn check(&self, configuration: &Configuration) -> Result<(), Error> {
        if (self.condition)(configuration) {
            Err(Error::configuration(self.message))
        } else {
            Ok(())
        }
    }
}

const RULES: [Rule; 2] = [
    Rule {
        message: "hours not provided",
        condition: |configuration| configuration.intervals().is_empty(),
    },
    Rule {
        message: "nonsensical hours provided",
        condition: |configuration| {
            configuration
                .intervals()
                .iter()
                .any(|interval| interval.is_empty())
        },
    },
];
