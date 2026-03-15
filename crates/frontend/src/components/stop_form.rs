use leptos::prelude::*;

use common::dtos::{CreateStopDto, StopDto, UpdateStopDto};

use crate::api;

#[component]
pub fn StopForm(
    trip_id: String,
    #[prop(into, optional)] initial_stop: Option<Signal<StopDto>>,
    #[prop(into)] on_success: RwSignal<bool>,
    max_sequence: i32,
    previous_odometer: i32,
) -> impl IntoView {
    let is_edit_mode = initial_stop.is_some();

    let trip_id_create = trip_id.clone();
    let trip_id_update = trip_id.clone();

    let sequence = RwSignal::new(if is_edit_mode { 0 } else { max_sequence + 1 });
    let odometer = RwSignal::new(String::new());
    let location = RwSignal::new(String::new());
    let reason = RwSignal::new(String::new());
    let other_notes = RwSignal::new(String::new());

    // Initialize from initial_stop if edit mode
    Effect::new(move || {
        if let Some(stop_signal) = initial_stop {
            let stop = stop_signal.get();
            sequence.set(stop.sequence);
            odometer.set(stop.odometer.to_string());
            location.set(stop.location);
            reason.set(stop.reason);
            other_notes.set(stop.other_notes.unwrap_or_default());
        }
    });

    // Actions for create and update
    let create_action = Action::new_local(move |_: &()| {
        let data = CreateStopDto {
            sequence: sequence.get(),
            odometer: odometer.get().parse().unwrap_or(0),
            location: location.get(),
            reason: reason.get(),
            other_notes: if other_notes.get().is_empty() {
                None
            } else {
                Some(other_notes.get())
            },
        };
        let trip_id = trip_id_create.clone();
        async move { api::create_stop(&trip_id, &data).await }
    });

    let update_action = Action::new_local(move |_: &()| {
        let data = UpdateStopDto {
            sequence: Some(sequence.get()),
            odometer: Some(odometer.get().parse().unwrap_or(0)),
            location: Some(location.get()),
            reason: Some(reason.get()),
            other_notes: if other_notes.get().is_empty() {
                None
            } else {
                Some(other_notes.get())
            },
        };
        let stop_id = initial_stop.unwrap().get().id.clone();
        let trip_id = trip_id_update.clone();
        async move { api::update_stop(&trip_id, &stop_id, &data).await }
    });

    // Handle success
    Effect::new(move || {
        let is_success = if is_edit_mode {
            update_action
                .value()
                .get()
                .map(|res| res.is_ok())
                .unwrap_or_default()
        } else {
            create_action
                .value()
                .get()
                .map(|res| res.is_ok())
                .unwrap_or_default()
        };

        if is_success {
            on_success.set(true);
        }
    });

    let is_submitting = if is_edit_mode {
        update_action.pending()
    } else {
        create_action.pending()
    };

    let odometer_invalid = move || {
        odometer
            .get()
            .parse::<i32>()
            .map(|o| o <= previous_odometer)
            .unwrap_or(false)
    };

    view! {
        <div class="border rounded p-4 bg-white">
            <h3 class="text-lg font-semibold mb-4">
                {if is_edit_mode { "Edit Stop" } else { "Add Stop" }}
            </h3>

            <fieldset disabled=is_submitting class="space-y-4">
                <div>
                    <label class="block text-sm font-medium mb-1">Sequence</label>
                    <input
                        type="number"
                        class="w-full px-3 py-2 border rounded bg-gray-100"
                        prop:value=move || sequence.get()
                        disabled=true
                    />
                    <p class="text-xs text-gray-500 mt-1">"Auto-calculated"</p>
                </div>

                <div>
                    <label class="block text-sm font-medium mb-1">Odometer (km)</label>
                    <input
                        type="number"
                        class="w-full px-3 py-2 border rounded"
                        class:border-red-500=move || odometer_invalid()
                        placeholder="e.g., 50000"
                        bind:value=odometer
                    />
                    {move || {
                        if odometer_invalid() {
                            view! {
                                <p class="text-xs text-red-600 mt-1">
                                    "Odometer must be greater than previous stop (" {previous_odometer} " km)"
                                </p>
                            }
                            .into_any()
                        } else {
                            view! { <></> }.into_any()
                        }
                    }}
                </div>

                <div>
                    <label class="block text-sm font-medium mb-1">Location (Required)</label>
                    <input
                        type="text"
                        class="w-full px-3 py-2 border rounded"
                        placeholder="e.g., Gas station, Lunch stop"
                        bind:value=location
                    />
                </div>

                <div>
                    <label class="block text-sm font-medium mb-1">Reason (Required)</label>
                    <input
                        type="text"
                        class="w-full px-3 py-2 border rounded"
                        placeholder="e.g., Refuel, Passenger pickup"
                        bind:value=reason
                    />
                </div>

                <div>
                    <label class="block text-sm font-medium mb-1">Other Notes (Optional)</label>
                    <textarea
                        class="w-full px-3 py-2 border rounded"
                        placeholder="Additional information"
                        bind:value=other_notes
                    />
                </div>

                <div class="flex gap-2">
                    <button
                        type="button"
                        class="px-4 py-2 bg-green-500 text-white rounded hover:bg-green-600 disabled:bg-gray-400"
                        on:click=move |_| {
                            if is_edit_mode {
                                update_action.dispatch(());
                            } else {
                                create_action.dispatch(());
                            }
                        }
                        disabled=move || { is_submitting.get() || odometer_invalid() || location.get().is_empty() || reason.get().is_empty() }
                    >
                        {if is_submitting.get() {
                            if is_edit_mode {
                                "Updating..."
                            } else {
                                "Creating..."
                            }
                        } else {
                            if is_edit_mode {
                                "Update Stop"
                            } else {
                                "Add Stop"
                            }
                        }}
                    </button>
                    <button
                        type="button"
                        class="px-4 py-2 bg-gray-500 text-white rounded hover:bg-gray-600 disabled:bg-gray-400"
                        on:click=move |_| on_success.set(false)
                        disabled=is_submitting
                    >
                        "Cancel"
                    </button>
                </div>

                {move || {
                    let error = if is_edit_mode {
                        update_action
                            .value()
                            .get()
                            .and_then(|res| res.err())
                    } else {
                        create_action
                            .value()
                            .get()
                            .and_then(|res| res.err())
                    };

                    error.map(|err| {
                        view! {
                            <div class="text-red-600 text-sm">{err.to_string()}</div>
                        }
                    })
                }}
            </fieldset>
        </div>
    }
}
