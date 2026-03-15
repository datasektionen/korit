use leptos::prelude::*;

use common::dtos::{CreateCarDto, FuelTypeDto};

use crate::api;

#[component]
pub fn AdminCarsView() -> impl IntoView {
    // Load all cars (admin only)
    let cars = LocalResource::new(move || async move { api::list_all_cars().await });

    let cars_memo = Memo::new(move |_| {
        cars.get()
            .map(|res| res.unwrap_or_default())
            .unwrap_or_default()
    });

    let (show_create_form, set_show_create_form) = signal(false);

    // Form state
    let car_name = RwSignal::new(String::new());
    let car_plate = RwSignal::new(String::new());
    let fuel_type = RwSignal::new(FuelTypeDto::Petrol);
    let min_odometer = RwSignal::new(String::new());
    let max_odometer = RwSignal::new(String::new());
    let description = RwSignal::new(String::new());

    // Create car action
    let create_action = Action::new_local(move |_: &()| {
        let data = CreateCarDto {
            car_name: car_name.get(),
            car_plate: car_plate.get(),
            fuel_type: fuel_type.get(),
            minimum_odometer: min_odometer.get().parse().ok(),
            maximum_odometer: max_odometer.get().parse().ok(),
            description: Some(description.get()),
        };
        async move { api::create_car(&data).await }
    });

    // Refresh cars after successful creation
    Effect::new(move || {
        if create_action
            .value()
            .get()
            .map(|res| res.is_ok())
            .unwrap_or_default()
        {
            cars.refetch();
            set_show_create_form.set(false);
            car_name.set(String::new());
            car_plate.set(String::new());
            fuel_type.set(FuelTypeDto::Petrol);
            min_odometer.set(String::new());
            max_odometer.set(String::new());
            description.set(String::new());
        }
    });

    let is_submitting = create_action.pending();

    view! {
        <Transition fallback=|| view! { <div>Loading cars...</div> }>
            {move || Suspend::new(async move { cars.await.map(|_| ()) })}

            <div class="container mx-auto px-4 py-6">
                <h1 class="text-3xl font-bold mb-6">Manage Cars (Admin)</h1>

                {move || {
                    let car_list = cars_memo.get();
                    if car_list.is_empty() {
                        view! {
                            <div class="text-center py-8">
                                <p class="text-gray-500">No cars configured yet</p>
                            </div>
                        }
                        .into_any()
                    } else {
                        view! {
                            <div class="overflow-x-auto mb-8">
                                <table class="w-full border-collapse border border-gray-300">
                                    <thead class="bg-gray-100">
                                        <tr>
                                            <th class="border p-2 text-left">Name</th>
                                            <th class="border p-2 text-left">Plate</th>
                                            <th class="border p-2 text-left">Fuel Type</th>
                                            <th class="border p-2 text-left">Min Odometer</th>
                                            <th class="border p-2 text-left">Max Odometer</th>
                                            <th class="border p-2 text-left">Disabled</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        <For
                                            each=move || cars_memo.get()
                                            key=|car| car.id.clone()
                                            children=move |car| {
                                                view! {
                                                    <tr class="hover:bg-gray-50">
                                                        <td class="border p-2">{car.car_name}</td>
                                                        <td class="border p-2">{car.car_plate}</td>
                                                        <td class="border p-2">
                                                            {match car.fuel_type {
                                                                FuelTypeDto::Petrol => "Petrol",
                                                                FuelTypeDto::Diesel => "Diesel",
                                                                FuelTypeDto::Electric => "Electric",
                                                                FuelTypeDto::Hybrid => "Hybrid",
                                                            }}
                                                        </td>
                                                        <td class="border p-2">
                                                            {car
                                                                .minimum_odometer
                                                                .map(|o| o.to_string())
                                                                .unwrap_or_else(|| "-".to_string())}
                                                        </td>
                                                        <td class="border p-2">
                                                            {car
                                                                .maximum_odometer
                                                                .map(|o| o.to_string())
                                                                .unwrap_or_else(|| "-".to_string())}
                                                        </td>
                                                        <td class="border p-2">
                                                            {if car.disabled { "Yes" } else { "No" }}
                                                        </td>
                                                    </tr>
                                                }
                                            }
                                        />
                                    </tbody>
                                </table>
                            </div>
                        }
                        .into_any()
                    }
                }}

                // Create car form
                <div class="mt-8">
                    {move || {
                        if !show_create_form.get() {
                            view! {
                                <button
                                    class="px-4 py-2 bg-blue-500 text-white rounded hover:bg-blue-600"
                                    on:click=move |_| set_show_create_form.set(true)
                                >
                                    "Add Car"
                                </button>
                            }
                            .into_any()
                        } else {
                            view! {
                                <div class="border rounded p-4 bg-gray-50">
                                    <h2 class="text-xl font-semibold mb-4">Add New Car</h2>
                                    <fieldset disabled=is_submitting class="space-y-4">
                                        <div>
                                            <label class="block text-sm font-medium mb-1">
                                                "Car Name"
                                            </label>
                                            <input
                                                type="text"
                                                class="w-full px-3 py-2 border rounded"
                                                placeholder="e.g., Volkswagen Golf"
                                                bind:value=car_name
                                            />
                                        </div>

                                        <div>
                                            <label class="block text-sm font-medium mb-1">
                                                "Car Plate"
                                            </label>
                                            <input
                                                type="text"
                                                class="w-full px-3 py-2 border rounded"
                                                placeholder="e.g., ABC 123"
                                                bind:value=car_plate
                                            />
                                        </div>

                                        <div>
                                            <label class="block text-sm font-medium mb-1">
                                                "Fuel Type"
                                            </label>
                                            <select
                                                class="w-full px-3 py-2 border rounded"
                                                on:change=move |ev| {
                                                    let value = event_target_value(&ev);
                                                    fuel_type.set(match value.as_str() {
                                                        "diesel" => FuelTypeDto::Diesel,
                                                        "electric" => FuelTypeDto::Electric,
                                                        "hybrid" => FuelTypeDto::Hybrid,
                                                        _ => FuelTypeDto::Petrol,
                                                    });
                                                }
                                            >
                                                <option value="petrol">Petrol</option>
                                                <option value="diesel">Diesel</option>
                                                <option value="electric">Electric</option>
                                                <option value="hybrid">Hybrid</option>
                                            </select>
                                        </div>

                                        <div>
                                            <label class="block text-sm font-medium mb-1">
                                                "Min Odometer (Optional)"
                                            </label>
                                            <input
                                                type="number"
                                                class="w-full px-3 py-2 border rounded"
                                                placeholder="0"
                                                bind:value=min_odometer
                                            />
                                        </div>

                                        <div>
                                            <label class="block text-sm font-medium mb-1">
                                                "Max Odometer (Optional)"
                                            </label>
                                            <input
                                                type="number"
                                                class="w-full px-3 py-2 border rounded"
                                                placeholder="999999"
                                                bind:value=max_odometer
                                            />
                                        </div>

                                        <div>
                                            <label class="block text-sm font-medium mb-1">
                                                "Description (Optional)"
                                            </label>
                                            <textarea
                                                class="w-full px-3 py-2 border rounded"
                                                placeholder="Car notes or description"
                                                bind:value=description
                                            />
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
                                                        "Create Car"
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
