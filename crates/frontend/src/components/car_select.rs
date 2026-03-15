use leptos::prelude::*;

use common::dtos::CarDto;

#[component]
pub fn CarSelect(
    #[prop(into)] selected_car_id: RwSignal<Option<String>>,
    #[prop(into)] cars: Signal<Vec<CarDto>>,
    #[prop(into, optional)] disabled: Signal<bool>,
) -> impl IntoView {
    view! {
        <select
            class="w-full px-3 py-2 border rounded"
            prop:value=move || {
                selected_car_id
                    .get()
                    .unwrap_or_else(|| String::new())
            }
            on:change=move |ev| {
                let value = event_target_value(&ev);
                selected_car_id.set(
                    if value.is_empty() {
                        None
                    } else {
                        Some(value)
                    },
                );
            }
            disabled=disabled
        >
            <option value="">
                "No car selected"
            </option>
            {move || {
                cars.get()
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
    }
}
