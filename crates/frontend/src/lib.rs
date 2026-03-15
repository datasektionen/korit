use components::layout::Layout;
use leptos::prelude::*;
use leptos_meta::*;
use leptos_router::{components::*, path};
use pages::{
    admin_cars_view::AdminCarsView, admin_trips_view::AdminTripsView,
    create_slide_group::CreateSlideGroup, edit_trip::EditTrip, past_trips::PastTrips,
    screen_feed::ScreenFeed, slide_group::EditSlideGroup, trip_home::TripHome,
    trip_layout::TripLayout,
};

// Modules
mod api;
mod components;
mod context;
mod pages;
mod utils;

// Top-Level pages
use crate::pages::home::Home;

/// An app router which renders the homepage and handles 404's
#[component]
pub fn App() -> impl IntoView {
    // Provides context that manages stylesheets, titles, meta tags, etc.
    provide_meta_context();

    provide_context(LocalResource::new(async move || api::user_info().await));

    view! {
        <Html attr:lang="en" attr:dir="ltr" />

        // sets the document title
        <Title text="Körit - Trip Logger" />

        // injects metadata in the <head> of the page
        <Meta charset="UTF-8" />
        <Meta name="viewport" content="width=device-width, initial-scale=1.0" />

        <Router>
            <Routes fallback=|| view! { NotFound }>
                <ParentRoute path=path!("/") view=TripLayout>
                    <Route path=path!("") view=TripHome />
                    <Route path=path!(":id") view=EditTrip />
                    <Route path=path!("past") view=PastTrips />
                </ParentRoute>
                <Route path=path!("/feed/:id") view=ScreenFeed />
                <ParentRoute path=path!("/admin") view=Layout>
                    <Route path=path!("trips") view=AdminTripsView />
                    <Route path=path!("cars") view=AdminCarsView />
                </ParentRoute>
            </Routes>
        </Router>
    }
}
