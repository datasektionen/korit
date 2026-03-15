use leptos::prelude::*;

use crate::api;
use crate::components::TripItem;

#[component]
pub fn AdminTripsView() -> impl IntoView {
    // Load all trips (admin only - backend will return 403 if not authorized)
    let trips = LocalResource::new(move || async move { api::list_all_trips().await });

    let trips_memo = Memo::new(move |_| {
        trips.get()
            .map(|res| res.unwrap_or_default())
            .unwrap_or_default()
    });

    view! {
        <Transition fallback=|| view! { <div>Loading all trips...</div> }>
            {move || Suspend::new(async move { trips.await.map(|_| ()) })}

            <div class="container mx-auto px-4 py-6">
                <h1 class="text-3xl font-bold mb-6">All Trips (Admin)</h1>

                {move || {
                    let trip_list = trips_memo.get();
                    if trip_list.is_empty() {
                        view! {
                            <div class="text-center py-8">
                                <p class="text-gray-500">No trips found</p>
                            </div>
                        }
                        .into_any()
                    } else {
                        view! {
                            <div class="space-y-4">
                                <For
                                    each=move || trips_memo.get()
                                    key=|trip| trip.id.clone()
                                    children=move |trip| {
                                        let trip_signal = Signal::derive(move || {
                                            trips_memo.get().into_iter().find(|t| t.id == trip.id)
                                        });
                                        view! {
                                            <Show when=move || trip_signal.get().is_some()>
                                                <div class="bg-blue-50 p-4 rounded">
                                                    <p class="text-sm text-gray-600">
                                                        "Owner: " {trip_signal.get().unwrap().owner_id.clone().unwrap_or_else(|| "Not logged in".to_string())}
                                                    </p>
                                                    <TripItem
                                                        trip=Signal::derive(move || {
                                                            trip_signal.get().unwrap()
                                                        })
                                                        editable=Signal::derive(move || false)
                                                    />
                                                </div>
                                            </Show>
                                        }
                                    }
                                />
                            </div>
                        }
                        .into_any()
                    }
                }}
            </div>
        </Transition>
    }
}
