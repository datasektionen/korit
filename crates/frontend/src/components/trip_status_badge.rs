use leptos::prelude::*;

use common::dtos::TripStatusDto;

#[component]
pub fn TripStatusBadge(#[prop(into)] status: Signal<TripStatusDto>) -> impl IntoView {
    view! {
        {move || {
            let (bg, text) = match status.get() {
                TripStatusDto::Active => ("bg-green-100", "text-green-800"),
                TripStatusDto::Submitted => ("bg-gray-100", "text-gray-800"),
            };
            view! {
                <span class=format!("px-3 py-1 rounded-full text-sm font-medium {} {}", bg, text)>
                    {match status.get() {
                        TripStatusDto::Active => "Active",
                        TripStatusDto::Submitted => "Submitted",
                    }}
                </span>
            }
        }}
    }
}
