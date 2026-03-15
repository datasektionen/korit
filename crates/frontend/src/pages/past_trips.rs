use leptos::prelude::*;

use common::dtos::TripStatusDto;

use crate::api;
use crate::components::TripItem;

#[component]
pub fn PastTrips() -> impl IntoView {
    // Load all user trips (we'll filter for submitted ones)
    let trips = LocalResource::new(move || async move { api::list_user_trips().await });

    let trips_memo = Memo::new(move |_| {
        trips.get()
            .map(|res| res.unwrap_or_default())
            .unwrap_or_default()
            .into_iter()
            .filter(|t| t.status == TripStatusDto::Submitted)
            .collect::<Vec<_>>()
    });

    view! {
        <Transition fallback=|| view! { <div>Loading past trips...</div> }>
            {move || Suspend::new(async move { trips.await.map(|_| ()) })}

            <div class="container mx-auto px-4 py-6">
                <h1 class="text-3xl font-bold mb-6">Past Trips</h1>

                {move || {
                    let trip_list = trips_memo.get();
                    if trip_list.is_empty() {
                        view! {
                            <div class="text-center py-8">
                                <p class="text-gray-500">No past trips yet</p>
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
                                                <TripItem
                                                    trip=Signal::derive(move || {
                                                        trip_signal.get().unwrap()
                                                    })
                                                    editable=Signal::derive(move || false)
                                                />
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
