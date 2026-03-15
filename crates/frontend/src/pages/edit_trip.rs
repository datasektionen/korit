use leptos::prelude::*;
use leptos_router::hooks::use_location;

use common::dtos::TripStatusDto;

use crate::api;
use crate::components::{StopItem, TripStatusBadge, TripTypeBadge};

#[component]
pub fn EditTrip() -> impl IntoView {
    let location = use_location();

    // Extract trip ID from URL path - take second segment (after /trip)
    let trip_id = move || {
        location
            .pathname
            .get()
            .split('/')
            .nth(2)
            .unwrap_or("")
            .to_string()
    };

    // Load trip data
    let trip = LocalResource::new(move || {
        let id = trip_id();
        async move { api::get_trip(&id).await }
    });

    let trip_memo = Memo::new(move |_| trip.get().and_then(|res| res.ok()));

    // Actions
    let submit_action = Action::new_local(move |_: &()| {
        let id = trip_id();
        async move { api::submit_trip(&id).await }
    });

    let delete_action = Action::new_local(move |_: &()| {
        let id = trip_id();
        async move { api::delete_trip(&id).await }
    });

    // Refresh trip after submit
    Effect::new(move || {
        if submit_action
            .value()
            .get()
            .map(|res| res.is_ok())
            .unwrap_or_default()
        {
            trip.refetch();
        }
    });

    let is_submitting_submit = submit_action.pending();
    let is_submitting_delete = delete_action.pending();

    view! {
        <Transition fallback=|| view! { <div>"Loading trip..."</div> }>
            {move || Suspend::new(async move { trip.await.map(|_| ()) })}

            <div class="container mx-auto px-4 py-6">
                {move || {
                    trip_memo.get().map(|trip_data| {
                        let stops = trip_data.stops.clone();
                        let is_active = trip_data.status == TripStatusDto::Active;
                        view! {
                            <div class="mb-6">
                                <div class="flex items-center justify-between mb-4">
                                    <h1 class="text-3xl font-bold">
                                        "Trip " {trip_data.id.chars().take(8).collect::<String>()} "..."
                                    </h1>
                                    <TripStatusBadge status=Signal::derive(move || trip_data.status.clone()) />
                                </div>

                                <p class="mb-2">
                                    <span class="font-medium">Driver:</span> " " {trip_data.driver_kth_id.clone()}
                                </p>

                                <div class="mb-2">
                                    <TripTypeBadge trip_type=Signal::derive(move || trip_data.trip_type.clone()) />
                                </div>

                                <div class="mt-4 space-y-2">
                                    {move || {
                                        if is_active {
                                            view! {
                                                <div class="flex gap-2">
                                                    <button
                                                        class="px-4 py-2 bg-green-600 text-white rounded hover:bg-green-700 disabled:bg-gray-400"
                                                        on:click=move |_| { let _ = submit_action.dispatch(()); }
                                                        disabled=is_submitting_submit
                                                    >
                                                        "Submit Trip"
                                                    </button>
                                                    <button
                                                        class="px-4 py-2 bg-red-600 text-white rounded hover:bg-red-700 disabled:bg-gray-400"
                                                        on:click=move |_| { let _ = delete_action.dispatch(()); }
                                                        disabled=is_submitting_delete
                                                    >
                                                        "Delete Trip"
                                                    </button>
                                                </div>
                                            }
                                            .into_any()
                                        } else {
                                            view! { <></> }.into_any()
                                        }
                                    }}
                                </div>
                            </div>

                            <div class="mt-8">
                                <h2 class="text-2xl font-semibold mb-4">
                                    "Stops (" {stops.len()} ")"
                                </h2>
                                {move || {
                                    if stops.is_empty() {
                                        view! {
                                            <div class="text-center py-8 text-gray-500">
                                                "No stops yet"
                                            </div>
                                        }
                                        .into_any()
                                    } else {
                                        view! {
                                            <div class="space-y-2">
                                                {stops.iter().map(|stop| {
                                                    let stop_clone = stop.clone();
                                                    view! {
                                                        <StopItem
                                                            stop=Signal::derive(move || stop_clone.clone())
                                                            sequence=stop.sequence
                                                            editable=Signal::derive(move || is_active)
                                                            trip_id=trip_data.id.clone()
                                                        />
                                                    }
                                                }).collect_view()}
                                            </div>
                                        }
                                        .into_any()
                                    }
                                }}
                                {move || {
                                    if is_active {
                                        view! {
                                            <button class="mt-4 px-4 py-2 bg-blue-500 text-white rounded hover:bg-blue-600">
                                                "Add Stop"
                                            </button>
                                        }
                                        .into_any()
                                    } else {
                                        view! { <></> }.into_any()
                                    }
                                }}
                            </div>
                        }
                    })
                }}
            </div>
        </Transition>
    }
}
