// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;
use crate::user_points::UserPoint;

fn plan_names(flight: &Flight) -> Vec<&str> {
    flight
        .deck
        .navigation()
        .plan()
        .legs()
        .iter()
        .map(|leg| leg.ends_at().unwrap().ident.as_str())
        .collect()
}

/// Opening an entry while the cursor rests on the active leg keeps the insertion spot on that
/// leg even if the flight advances to the next leg before ENT is pressed.
///
/// [2: FPL-088]
#[test]
fn entry_pins_insertion_spot_when_active_leg_advances_during_typing() {
    for on in [Display::Flight, Display::MultiFunction] {
        let mut points = UserPoints::default();
        assert!(points.add(UserPoint {
            ident: Ident::new("B").unwrap(),
            at: LatLon::new(0.2, 0.0),
            comment: crate::user_points::Comment::EMPTY,
            is_temporary: false,
        }));
        let mut flight = Flight::new(&[&corner]);
        flight.deck.take_user_points(&points);
        flight.says.track_deg = Some(0.0);
        flight.activate(1);
        let open = if on == Display::Flight {
            &[Act::FlightPlan][..]
        } else {
            &[Act::FlightPlan, Act::PushFms][..]
        };
        flight.work_on(on, open);
        // Start typing "B" without moving the cursor first (blank + 2 clicks -> 'B').
        flight.work_on(on, &[Act::SmallFms(3)]);
        // Fly past ONE so TWO becomes active before ENT is pressed.
        flight.fly(9.0);
        assert_eq!(flight.goal(), "TWO");
        flight.work_on(on, &[Act::Enter]);
        assert_eq!(plan_names(&flight), ["AAAA", "B", "ONE", "TWO", "BBBB"]);
    }
}
