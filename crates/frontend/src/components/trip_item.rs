use leptos::prelude::*;
use leptos_router::components::A;

use common::dtos::TripDto;

use crate::components::{TripStatusBadge, TripTypeBadge};

#[component]
pub fn TripItem(
    #[prop(into)] trip: Signal<TripDto>,
    #[prop(into)] editable: Signal<bool>,
    #[prop(into, optional)] on_refresh: Option<Action<(), ()>>,
) -> impl IntoView {
    view! {
        <div class="border rounded p-4 bg-white shadow-sm hover:shadow-md transition-shadow">
            <div class="flex items-start justify-between">
                <div class="flex-1">
                    <div class="flex items-center gap-2 mb-2">
                        <A href=format!("/trip/{}", trip.get().id)>
                            <span class="text-blue-600 hover:underline font-mono text-sm">
                                {trip.get().id.chars().take(8).collect::<String>()} "..."
                            </span>
                        </A>
                        <TripStatusBadge status=Signal::derive(move || trip.get().status) />
                        <TripTypeBadge trip_type=Signal::derive(move || trip.get().trip_type) />
                    </div>

                    <div class="grid grid-cols-2 gap-4 text-sm">
                        <div>
                            <p class="text-gray-600">Driver</p>
                            <p class="font-medium">{trip.get().driver_kth_id}</p>
                        </div>

                        <div>
                            <p class="text-gray-600">Stops</p>
                            <p class="font-medium">{trip.get().stops.len()}</p>
                        </div>

                        {trip.get().car_id.as_ref().map(|_| {
                            view! {
                                <div>
                                    <p class="text-gray-600">Car</p>
                                    <p class="font-medium">
                                        "Selected"
                                    </p>
                                </div>
                            }
                        })}

                        <div>
                            <p class="text-gray-600">Created</p>
                            <p class="font-medium text-xs">
                                {trip.get().created_at.format("%Y-%m-%d %H:%M").to_string()}
                            </p>
                        </div>
                    </div>
                </div>

                <div class="flex gap-2">
                    <A href=format!("/trip/{}", trip.get().id)>
                        <button class="px-3 py-1 bg-blue-500 text-white rounded text-sm hover:bg-blue-600">
                            "View"
                        </button>
                    </A>
                </div>
            </div>
        </div>
    }
}
