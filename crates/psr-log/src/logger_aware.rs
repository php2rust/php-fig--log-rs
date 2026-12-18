//! Port of psr/log's LoggerAwareInterface.php and LoggerAwareTrait.php:
//! an object that is given its logger after it is made (setter
//! injection).
//!
//! PHP's trait adds a `?LoggerInterface $logger` property and its
//! `setLogger()` to a class. Here [`LoggerAware`] is that property: a type
//! keeps one as a field and gives its `set_logger()` to it.
//!
//! psr/log copyright (c) PHP Framework Interoperability Group; MIT.
//!
//! Upstream: psr/log src/LoggerAwareInterface.php src/LoggerAwareTrait.php

use std::{fmt, sync};

use crate::LoggerInterface;

/// A logger that its holders share, as PHP objects share one instance.
#[expect(
    clippy::disallowed_types,
    reason = "a logger is shared by every object that is given it"
)]
pub type SharedLogger = sync::Arc<dyn LoggerInterface>;

/// `LoggerAwareInterface`: describes a logger-aware instance.
pub trait LoggerAwareInterface {
    /// `setLogger($logger)`: sets a logger instance on the object.
    fn set_logger(&mut self, logger: SharedLogger);
}

/// `LoggerAwareTrait`: the logger an object was given, if any.
#[derive(Clone, Default)]
pub struct LoggerAware {
    /// `protected ?LoggerInterface $logger = null`.
    logger: Option<SharedLogger>,
}

impl LoggerAware {
    /// `$this->logger`: `None` until a logger is set.
    pub fn logger(&self) -> Option<&SharedLogger> {
        self.logger.as_ref()
    }
}

impl LoggerAwareInterface for LoggerAware {
    fn set_logger(&mut self, logger: SharedLogger) {
        self.logger = Some(logger);
    }
}

impl fmt::Debug for LoggerAware {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LoggerAware")
            .field("logger", &self.logger.as_ref().map(|_| "LoggerInterface"))
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::NullLogger;

    #[test]
    fn logger_is_none_until_set() {
        assert!(LoggerAware::default().logger().is_none());
    }

    #[test]
    #[expect(
        clippy::disallowed_types,
        reason = "the test checks that the same shared logger is kept"
    )]
    fn set_logger_keeps_the_logger() {
        let logger: SharedLogger = sync::Arc::new(NullLogger);
        let mut aware = LoggerAware::default();
        aware.set_logger(sync::Arc::clone(&logger));
        assert!(
            aware
                .logger()
                .is_some_and(|l| sync::Arc::ptr_eq(l, &logger))
        );
    }
}
