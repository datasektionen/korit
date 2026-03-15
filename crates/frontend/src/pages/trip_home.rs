use leptos::prelude::*;

use common::dtos::{CreateTripDto, TripTypeDto};

use crate::api;
use crate::components::{TripItem, TripTypeSelect};
use crate::context::{CarListContext, TripRefreshContext};

#[component]
pub fn TripHome() -> impl IntoView {
    // Load user's active trips
    let trips = LocalResource::new(move || async move { api::list_user_trips().await });

    let trips_memo = Memo::new(move |_| {
        trips.get()
            .map(|res| res.unwrap_or_default())
            .unwrap_or_default()
    });

    // Form state
    let (show_create_form, set_show_create_form) = signal(false);
    let driver_id = RwSignal::new(String::new());
    let trip_type = RwSignal::new(TripTypeDto::Private);
    let selected_car = RwSignal::new(None::<String>);

    // Create trip action
    let create_action = Action::new_local(move |_: &()| {
        let data = CreateTripDto {
            driver_kth_id: driver_id.get(),
            trip_type: trip_type.get(),
            car_id: selected_car.get(),
        };
        async move { api::create_trip(&data).await }
    });

    // Refresh trips after successful creation
    Effect::new(move || {
        if create_action
            .value()
            .get()
            .map(|res| res.is_ok())
            .unwrap_or_default()
        {
            trips.refetch();
            set_show_create_form.set(false);
            driver_id.set(String::new());
            trip_type.set(TripTypeDto::Private);
            selected_car.set(None);
        }
    });

    // Get context
    let car_context = use_context::<CarListContext>().expect("to have CarListContext");
    let trip_context = use_context::<TripRefreshContext>().expect("to have TripRefreshContext");

    let is_submitting = create_action.pending();

    view! {
        <Transition fallback=|| view! { <div>Loading trips...</div> }>
            {move || Suspend::new(async move { trips.await.map(|_| ()) })}

            <div class="container mx-auto px-4 py-6">
                <h1 class="text-3xl font-bold mb-6">Active Trips</h1>

                {move || {
                    let trip_list = trips_memo.get();
                    if trip_list.is_empty() {
                        view! {
                            <div class="text-center py-8">
                                <p class="text-gray-500">No active trips yet</p>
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
                                                    editable=Signal::derive(move || true)
                                                    on_refresh=trip_context.refresh_trips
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

                // Create new trip section
                <div class="mt-8">
                    {move || {
                        if !show_create_form.get() {
                            view! {
                                <button
                                    class="px-4 py-2 bg-blue-500 text-white rounded hover:bg-blue-600"
                                    on:click=move |_| set_show_create_form.set(true)
                                >
                                    "Create New Trip"
                                </button>
                            }
                            .into_any()
                        } else {
                            view! {
                                <div class="border rounded p-4 bg-gray-50">
                                    <h2 class="text-xl font-semibold mb-4">Create New Trip</h2>
                                    <fieldset disabled=is_submitting class="space-y-4">
                                        <div>
                                            <label class="block text-sm font-medium mb-1">
                                                "Driver KTH ID"
                                            </label>
                                            <input
                                                type="text"
                                                class="w-full px-3 py-2 border rounded"
                                                placeholder="e.g., user@kth.se"
                                                bind:value=driver_id
                                            />
                                        </div>

                                        <div>
                                            <label class="block text-sm font-medium mb-1">
                                                "Trip Type"
                                            </label>
                                            <TripTypeSelect selected=trip_type />
                                        </div>

                                        <div>
                                            <label class="block text-sm font-medium mb-1">
                                                "Car (Optional)"
                                            </label>
                                            <select
                                                class="w-full px-3 py-2 border rounded"
                                                on:change=move |ev| {
                                                    let value = event_target_value(&ev);
                                                    selected_car.set(
                                                        if value.is_empty() {
                                                            None
                                                        } else {
                                                            Some(value)
                                                        },
                                                    );
                                                }
                                            >
                                                <option value="">
                                                    "No car selected"
                                                </option>
                                                {move || {
                                                    car_context
                                                        .cars
                                                        .get()
                                                        .into_iter()
                                                        .map(|car| {
                                                            view! {
                                                                <option value=car.id.clone()>
                                                                    {format!("{} ({})", car.car_name, car.car_plate)}
                                                                </option>
                                                            }
                                                        })
                                                        .collect_view()
                                                }}
                                            </select>
                                        </div>

                                        <div class="flex gap-2">
                                            <button
                                                type="button"
                                                class="px-4 py-2 bg-green-500 text-white rounded hover:bg-green-600 disabled:bg-gray-400"
                                                on:click=move |_| { let _ = create_action.dispatch(()); }
                                            >
                                                {move || {
                                                    if is_submitting.get() {
                                                        "Creating..."
                                                    } else {
                                                        "Create Trip"
                                                    }
                                                }}
                                            </button>
                                            <button
                                                type="button"
                                                class="px-4 py-2 bg-gray-500 text-white rounded hover:bg-gray-600 disabled:bg-gray-400"
                                                on:click=move |_| set_show_create_form.set(false)
                                                disabled=is_submitting
                                            >
                                                "Cancel"
                                            </button>
                                        </div>

                                        {move || {
                                            create_action
                                                .value()
                                                .get()
                                                .and_then(|res| res.err())
                                                .map(|err| {
                                                    view! {
                                                        <div class="text-red-600">
                                                            {err.to_string()}
                                                        </div>
                                                    }
                                                })
                                        }}
                                    </fieldset>
                                </div>
                            }
                            .into_any()
                        }
                    }}
                </div>
            </div>
        </Transition>
    }
}
