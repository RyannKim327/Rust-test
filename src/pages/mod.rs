use leptos::prelude::*;
use leptos_router::components::*;
use leptos_router::path;

mod index;
use index::Index;

#[component]
pub fn App() -> impl IntoView {
    view! {
        <Router>
            <Routes fallback=|| "Page not found">
                <Route path=path!("/") view=Index/>
            </Routes>
        </Router>
    }
}
