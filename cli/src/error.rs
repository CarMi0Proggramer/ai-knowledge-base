use thiserror::Error;

#[derive(Debug, Error)]
pub enum ContextError {
    #[error("environment variable {variable} is not set")]
    HomeNotSet { variable: &'static str },

    #[error("environment variable {variable} is empty")]
    HomeEmpty { variable: &'static str },

    #[error("could not determine the current directory")]
    CurrentDirUnavailable {
        #[source]
        source: std::io::Error,
    },
}
