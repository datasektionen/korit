use leptos::prelude::*;

use common::dtos::TripTypeDto;

#[component]
pub fn TripTypeBadge(#[prop(into)] trip_type: Signal<TripTypeDto>) -> impl IntoView {
    view! {
        {move || {
            let (bg, text) = match trip_type.get() {
                TripTypeDto::Private => ("bg-blue-100", "text-blue-800"),
                TripTypeDto::Chapter => ("bg-purple-100", "text-purple-800"),
            };
            view! {
                <span class=format!("px-3 py-1 rounded-full text-sm font-medium {} {}", bg, text)>
                    {match trip_type.get() {
                        TripTypeDto::Private => "Private",
                        TripTypeDto::Chapter => "Chapter",
                    }}
                </span>
            }
        }}
    }
}
