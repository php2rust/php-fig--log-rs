# Differences from PHP

This is the list of the known differences between `php2rs-php-fig-log` and `psr/log` 3.0.2.
Each one has its reason, and the test that fixes the behaviour of the port.
"Types" in the last column means that the compiler enforces it.

Review: the list was made from the source, the notes and the tests of the port on
2026-12-26. It waits for the approval of the owner.

| No. | In PHP | In this port | Reason | Test |
|---|---|---|---|---|
| 1 | `log()` takes any level. A logger throws `InvalidArgumentException` for a level that it does not know. | The level is the enum `LogLevel` with the eight levels of PSR-3. An unknown level does not compile, so the port has no `InvalidArgumentException`. | Rust types. | `lib.rs::level_methods_log_at_their_level`, Types |
| 2 | The message is a string or a `Stringable` object, and can hold any bytes. | The message is `&str` (UTF-8). | The Rust loggers write UTF-8 text. | Types |
| 3 | The context is an array with string or int keys. | It is an ordered list of names and values. A name is a `String`, and the same name can occur two times. | A log record keeps the order; no caller uses int keys. | `lib.rs::null_logger_accepts_everything`, Types |
| 4 | `AbstractLogger` and `LoggerTrait` give the eight level methods. | The trait `LoggerInterface` has these methods with a default body. | Rust traits have default methods, so a second type is not necessary. | `lib.rs::level_methods_log_at_their_level` |
| 5 | `LoggerAwareTrait` adds a property and `setLogger()` to a class. | `LoggerAware` is a value that a type keeps as a field. | A Rust trait cannot add a field. | `logger_aware.rs::set_logger_keeps_the_logger` |
| 6 | An implementation can run on one thread only. | `LoggerInterface` needs `Send + Sync`. | A logger is shared between threads. | Types |
