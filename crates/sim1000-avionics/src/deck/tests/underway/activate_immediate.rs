// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Course and deviation bar appear immediately on the step a leg is activated or inverted.

use super::*;

fn work_on(flight: &mut Flight, on: Display, acts: &[Act]) {
    let hands: Vec<_> = acts.iter().map(|act| Hand { on, act: *act }).collect();
    flight.now = flight.now.after(STEP);
    let (now, deck) = (flight.now, &mut flight.deck);
    flight.says.hand(flight.at, now, |readings| {
        let handed = HandedOver::new(Events::new().last(), readings);
        deck.step(now, handed, &hands).unwrap();
    });
}

#[test]
fn activate_leg_shows_course_and_deviation_on_same_step() {
    for on in [Display::Flight, Display::MultiFunction] {
        let mut flight = Flight::new(&[&corner]);
        flight.deck.set_variation(Variation(|_| Some(0.0)));
        flight.says.east_deg = Some(0.0);
        flight.says.track_deg = Some(0.0);
        flight.at = Some(LatLon::new(0.0, 0.0));
        // Step once without an active leg so `seen` is populated while `scale` is None.
        flight.step();
        assert_eq!(flight.deck.navigation().active(), None);

        let open = if on == Display::Flight {
            &[Act::FlightPlan][..]
        } else {
            &[Act::FlightPlan, Act::PushFms][..]
        };
        work_on(&mut flight, on, open);
        // Move past origin AAAA to ONE, open menu (Activate Leg), confirm.
        work_on(
            &mut flight,
            on,
            &[Act::LargeFms(1), Act::Menu, Act::Enter, Act::Enter],
        );
        let course = flight.deck.flight_display().unwrap().unit.shown().course;
        assert_eq!(flight.deck.navigation().active_place(), Some(1));
        assert!(course.degrees.is_some(), "{on:?}: missing course");
        assert!(course.deviation.is_some(), "{on:?}: missing deviation");
    }
}

#[test]
fn invert_without_active_leg_shows_course_and_deviation_on_same_step() {
    let mut flight = Flight::new(&[&corner]);
    flight.deck.set_variation(Variation(|_| Some(0.0)));
    flight.says.east_deg = Some(0.0);
    flight.says.track_deg = Some(0.0);
    flight.at = Some(LatLon::new(0.0, 0.0));
    flight.step();
    assert_eq!(flight.deck.navigation().active(), None);
    // Open FPL window, open menu (Delete=0 -> Invert=1), confirm.
    flight.work(&[
        Act::FlightPlan,
        Act::Menu,
        Act::LargeFms(1),
        Act::Enter,
        Act::Enter,
    ]);
    let course = flight.deck.flight_display().unwrap().unit.shown().course;
    assert_eq!(flight.deck.navigation().active_place(), Some(1));
    assert!(course.degrees.is_some(), "missing course after invert");
    assert!(course.deviation.is_some(), "missing deviation after invert");
}
