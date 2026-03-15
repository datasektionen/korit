use leptos::prelude::*;
use leptos_router::components::*;

use crate::api;
use crate::components::topbar::Topbar;
use crate::context::{CarListContext, TripRefreshContext};

/// Trip layout page - parent route for /trip/* routes
/// Provides CarListContext and TripRefreshContext to child routes
#[component]
pub fn TripLayout() -> impl IntoView {
    // Load cars list for dropdown selections
    let cars = LocalResource::new(move || async move { api::list_cars().await });

    let cars_memo = Memo::new(move |_| {
        cars.get()
            .map(|res| res.unwrap_or_default())
            .unwrap_or_default()
    });

    // Create refresh action for child components to trigger
    let refresh_action = Action::new(move |_: &()| {
        cars.refetch();
        async {}
    });

    // Provide contexts to child routes
    provide_context(CarListContext {
        cars: cars_memo,
    });

    provide_context(TripRefreshContext {
        refresh_trips: refresh_action,
    });

    view! {
        <Topbar />
        <Transition fallback=|| view! { <div>"Loading..."</div> }>
            {move || Suspend::new(async move { cars.await.map(|_| ()) })}
            <Outlet />
        </Transition>
    }
}
