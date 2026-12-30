use crate::core::plugins::runtime::SystemDataProvider;

/// A `SystemDataProvider` that composes a primary provider with plugin-provided extras.
///
/// The primary provider (usually `SinfProvider`) handles `refresh_all()` and `snapshot()`.
/// Extra providers (from plugins) override specific methods like `gpu_info()`, `batteries()`,
/// `disk_io()`, or `system_info()`.
///
/// This allows plugins to inject data without modifying the primary provider.
pub struct CompositeProvider {
    pub(super) primary: Box<dyn SystemDataProvider>,
    pub(super) extras: Vec<Box<dyn SystemDataProvider>>,
}

impl CompositeProvider {
    pub fn new(primary: Box<dyn SystemDataProvider>) -> Self {
        Self {
            primary,
            extras: Vec::new(),
        }
    }

    /// Get the first non-empty result from extras for a method,
    /// falling back to a fallback closure on the primary.
    pub(super) fn first_non_empty<T: Clone>(
        &self,
        primary_fn: impl FnOnce() -> Vec<T>,
        extra_fn: impl Fn(&dyn SystemDataProvider) -> Vec<T>,
    ) -> Vec<T> {
        let primary_val = primary_fn();
        if !primary_val.is_empty() {
            return primary_val;
        }
        for extra in &self.extras {
            let val = extra_fn(extra.as_ref());
            if !val.is_empty() {
                return val;
            }
        }
        primary_val
    }
}
