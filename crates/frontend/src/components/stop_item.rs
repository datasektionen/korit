use leptos::prelude::*;

use common::dtos::StopDto;

#[component]
pub fn StopItem(
    #[prop(into)] stop: Signal<StopDto>,
    sequence: i32,
    #[prop(into)] editable: Signal<bool>,
    trip_id: String,
) -> impl IntoView {
    let (is_expanded, set_is_expanded) = signal(false);

    view! {
        <div class="border rounded p-3 bg-gray-50 hover:bg-gray-100 transition-colors">
            <div
                class="cursor-pointer flex items-start justify-between"
                on:click=move |_| set_is_expanded.update(|v| *v = !*v)
            >
                <div class="flex items-center gap-3 flex-1">
                    <div class="flex-shrink-0 font-bold text-blue-600 bg-blue-100 px-2 py-1 rounded text-sm">
                        {sequence}
                    </div>
                    <div class="flex-1 min-w-0">
                        <p class="font-medium truncate">{stop.get().location}</p>
                        <p class="text-sm text-gray-600">
                            "Odometer: " {stop.get().odometer.to_string()} " km"
                        </p>
                    </div>
                </div>
                <div class="text-2xl text-gray-400 flex-shrink-0">
                    {move || if is_expanded.get() { "▼" } else { "▶" }}
                </div>
            </div>

            {move || {
                if is_expanded.get() {
                    view! {
                        <div class="mt-3 pt-3 border-t space-y-2 text-sm">
                            <div>
                                <p class="text-gray-600 font-medium">Reason</p>
                                <p>{stop.get().reason}</p>
                            </div>

                            {stop.get().other_notes.as_ref().map(|notes| {
                                view! {
                                    <div>
                                        <p class="text-gray-600 font-medium">Notes</p>
                                        <p>{notes.clone()}</p>
                                    </div>
                                }
                            })}

                            <div class="text-xs text-gray-500">
                                "Created: " {stop.get().created_at.format("%Y-%m-%d %H:%M").to_string()}
                            </div>

                            {editable.get().then(|| {
                                view! {
                                    <div class="flex gap-2 pt-2">
                                        <button class="px-2 py-1 bg-blue-500 text-white rounded text-xs hover:bg-blue-600">
                                            "Edit"
                                        </button>
                                        <button class="px-2 py-1 bg-red-500 text-white rounded text-xs hover:bg-red-600">
                                            "Delete"
                                        </button>
                                    </div>
                                }
                            })}
                        </div>
                    }
                    .into_any()
                } else {
                    view! { <></> }.into_any()
                }
            }}
        </div>
    }
}
