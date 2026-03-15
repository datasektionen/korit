use leptos::prelude::*;

use common::dtos::TripTypeDto;

#[component]
pub fn TripTypeSelect(#[prop(into)] selected: RwSignal<TripTypeDto>) -> impl IntoView {
    view! {
        <select
            class="w-full px-3 py-2 border rounded"
            prop:value=move || {
                match selected.get() {
                    TripTypeDto::Private => "private",
                    TripTypeDto::Chapter => "chapter",
                }
            }
            on:change=move |ev| {
                let value = event_target_value(&ev);
                selected.set(match value.as_str() {
                    "chapter" => TripTypeDto::Chapter,
                    _ => TripTypeDto::Private,
                });
            }
        >
            <option value="private">Private</option>
            <option value="chapter">Chapter</option>
        </select>
    }
}
