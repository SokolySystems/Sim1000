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

#[test]
fn obs_release_does_not_double_advance_scale_ramp() {
    let dest_on_east = |plan: &mut Plan<LEGS>, numbers: &mut Numbers| -> Result<(), PlanRefusal> {
        let pt =
            |id, kind, lon| NavPoint::new(Ident::new(id).unwrap(), kind, LatLon::new(0.0, lon));
        plan.set_origin(
            Some(PlanEnd::at(pt("ORIG", PointKind::Airport, 0.0))),
            numbers,
        )?;
        plan.set_destination(
            Some(PlanEnd::at(pt("DEST", PointKind::Airport, 1.5))),
            numbers,
        )?;
        // ~30.8 NM west of DEST (at equator 1 deg ~= 60 NM -> 1.5 - 30.8/60 = 0.9867).
        plan.add(pt("ONE", PointKind::Fix, 1.5 - 30.8 / 60.0), numbers)?;
        Ok(())
    };
    let mut flight = Flight::new(&[&dest_on_east]);
    flight.deck.set_variation(Variation(|_| Some(0.0)));
    flight.says.east_deg = Some(0.0);
    flight.says.track_deg = Some(90.0);
    // Start outside 31 NM (enroute, full_nm = 2.0), enter terminal (<31 NM), then move 0.2 NM past ONE.
    flight.at = Some(LatLon::new(0.0, 1.5 - 31.1 / 60.0));
    flight.activate(1);
    flight.step();
    flight.at = Some(LatLon::new(0.0, 1.5 - 30.9 / 60.0));
    flight.step();
    let obs_slot = || {
        let keys = flight.deck.flight_display().unwrap().unit.shown().softkeys;
        (1u8..)
            .zip(keys)
            .find_map(|(slot, key)| key.filter(|key| key.label == "OBS").map(|_| slot))
            .unwrap()
    };
    let obs = obs_slot();
    // Hold OBS, place aircraft slightly north of centerline and 0.2 NM east of ONE (inside terminal).
    flight.work(&[Act::Softkey(obs)]);
    flight.at = Some(LatLon::new(0.005, 1.5 - 30.6 / 60.0));
    flight.step();
    let full_scale = |flight: &Flight| {
        let course = flight.deck.flight_display().unwrap().unit.shown().course;
        (-course.across_nm.unwrap() / course.deviation.unwrap()).abs()
    };
    let full_before = full_scale(&flight);
    // Scale is mid-transition between 2.0 and 1.0 NM.
    assert!(full_before > 1.2 && full_before < 1.8, "{full_before}");
    flight.work(&[Act::Softkey(obs)]);
    let full_after = full_scale(&flight);
    assert!(
        (full_after - full_before).abs() < 1e-9,
        "OBS release jumped scale from {full_before} to {full_after}"
    );
}
