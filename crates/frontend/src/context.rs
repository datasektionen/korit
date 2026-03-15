use common::dtos::{CarDto, ScreenDto};
use leptos::prelude::*;

#[derive(Clone)]
pub struct SlideGroupOptionsContext {
    pub refresh_group: Action<(), ()>,
}

#[derive(Clone)]
pub struct ScreenContext {
    pub screens: Memo<Vec<ScreenDto>>,
}

#[derive(Clone)]
pub struct TripRefreshContext {
    pub refresh_trips: Action<(), ()>,
}

#[derive(Clone)]
pub struct CarListContext {
    pub cars: Memo<Vec<CarDto>>,
}
