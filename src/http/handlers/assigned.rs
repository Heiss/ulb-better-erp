use laravel::inertia::{self, Page, props};

/// "Mir zugewiesen"; lists work items once the work-items bundle exists.
pub async fn index() -> Page {
    inertia::render("Assigned", props! {})
}
