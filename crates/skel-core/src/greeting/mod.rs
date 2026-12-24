//! Greetings: the template's placeholder for a pure function of the domain.

#[cfg(test)]
mod tests;

/// A greeting for `name`.
pub fn greet(name: &str) -> String {
    format!("Hello, {name}!")
}

/// A second greeting for `name`, with the `extra` feature.
#[cfg(feature = "extra")]
pub fn extra_greet(name: &str) -> String {
    format!("Hello again, {name}!")
}
