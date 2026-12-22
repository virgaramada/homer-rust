use homer::{
    Date, GuestCount, HomerError, Hotel, InventoryItem, ReservationRequest, ReservationStatus, Room,
};

fn date(value: &str) -> Date {
    Date::parse(value).unwrap()
}

fn room(id: u64, number: &str, capacity: u32, rate: u64) -> Room {
    Room {
        id,
        number: number.to_owned(),
        capacity,
        nightly_rate_cents: rate,
    }
}

fn guests(adults: u32, children: u32, infants: u32) -> GuestCount {
    GuestCount {
        adults,
        children,
        infants,
    }
}

fn hotel_with_room() -> Hotel {
    let mut hotel = Hotel::default();
    hotel.add_room(room(1, "101", 3, 12_500)).unwrap();
    hotel
}

#[test]
fn dates_validate_calendar_and_leap_days() {
    assert!(Date::parse("2024-02-29").is_ok());
    assert!(matches!(
        Date::parse("2023-02-29"),
        Err(HomerError::InvalidDate(_))
    ));
    assert!(Date::parse("2024-13-01").is_err());
}

#[test]
fn booking_calculates_nightly_charge_and_rejects_invalid_stays() {
    let mut hotel = hotel_with_room();
    let reservation = hotel
        .book(ReservationRequest {
            id: 1,
            customer_id: 20,
            code: "HMR0001".to_owned(),
            checkin: date("2024-02-28"),
            checkout: date("2024-03-01"),
            guests: guests(2, 1, 0),
            room_ids: vec![1],
        })
        .unwrap();
    assert_eq!(reservation.room_charge_cents, 25_000);
    assert!(matches!(
        hotel.book(ReservationRequest {
            id: 2,
            customer_id: 21,
            code: "HMR0002".to_owned(),
            checkin: date("2024-03-01"),
            checkout: date("2024-03-01"),
            guests: guests(1, 0, 0),
            room_ids: vec![1],
        }),
        Err(HomerError::InvalidValue("checkout date"))
    ));
}

#[test]
fn room_capacity_and_overlapping_reservations_are_enforced() {
    let mut hotel = hotel_with_room();
    assert!(matches!(
        hotel.book(ReservationRequest {
            id: 1,
            customer_id: 20,
            code: "HMR0001".to_owned(),
            checkin: date("2025-01-10"),
            checkout: date("2025-01-12"),
            guests: guests(3, 1, 0),
            room_ids: vec![1],
        }),
        Err(HomerError::RoomCapacityExceeded(1))
    ));
    hotel
        .book(ReservationRequest {
            id: 1,
            customer_id: 20,
            code: "HMR0001".to_owned(),
            checkin: date("2025-01-10"),
            checkout: date("2025-01-12"),
            guests: guests(2, 0, 0),
            room_ids: vec![1],
        })
        .unwrap();
    assert!(matches!(
        hotel.book(ReservationRequest {
            id: 2,
            customer_id: 21,
            code: "HMR0002".to_owned(),
            checkin: date("2025-01-11"),
            checkout: date("2025-01-13"),
            guests: guests(1, 0, 0),
            room_ids: vec![1],
        }),
        Err(HomerError::RoomUnavailable(1))
    ));
    assert!(hotel
        .book(ReservationRequest {
            id: 3,
            customer_id: 21,
            code: "HMR0003".to_owned(),
            checkin: date("2025-01-12"),
            checkout: date("2025-01-13"),
            guests: guests(1, 0, 0),
            room_ids: vec![1],
        })
        .is_ok());
}

#[test]
fn check_in_services_payment_and_checkout_follow_valid_transitions() {
    let mut hotel = hotel_with_room();
    hotel
        .book(ReservationRequest {
            id: 1,
            customer_id: 20,
            code: "HMR0001".to_owned(),
            checkin: date("2025-02-01"),
            checkout: date("2025-02-03"),
            guests: guests(1, 0, 0),
            room_ids: vec![1],
        })
        .unwrap();
    assert_eq!(
        hotel.add_service_charge(1, 1_000),
        Err(HomerError::InvalidReservationState)
    );
    hotel.check_in(1).unwrap();
    hotel.add_service_charge(1, 1_000).unwrap();
    hotel.record_payment(1, 10_000).unwrap();
    assert_eq!(
        hotel.record_payment(1, 16_001),
        Err(HomerError::PaymentExceedsBalance)
    );
    let invoice = hotel.check_out(1).unwrap();
    assert_eq!(invoice.total_cents, 26_000);
    assert_eq!(invoice.paid_cents, 10_000);
    assert_eq!(invoice.balance_cents, 16_000);
    assert_eq!(
        hotel.reservation(1).unwrap().status,
        ReservationStatus::CheckedOut
    );
    assert_eq!(hotel.check_out(1), Err(HomerError::AlreadyCheckedOut));
}

#[test]
fn cancellation_releases_a_room_for_new_booking() {
    let mut hotel = hotel_with_room();
    hotel
        .book(ReservationRequest {
            id: 1,
            customer_id: 20,
            code: "HMR0001".to_owned(),
            checkin: date("2025-05-01"),
            checkout: date("2025-05-02"),
            guests: guests(1, 0, 0),
            room_ids: vec![1],
        })
        .unwrap();
    hotel.cancel(1).unwrap();
    let next = hotel.book(ReservationRequest {
        id: 2,
        customer_id: 21,
        code: "HMR0002".to_owned(),
        checkin: date("2025-05-01"),
        checkout: date("2025-05-02"),
        guests: guests(1, 0, 0),
        room_ids: vec![1],
    });
    assert!(next.is_ok());
}

#[test]
fn stock_receiving_and_issuing_never_allow_negative_inventory() {
    let mut hotel = Hotel::default();
    hotel
        .add_inventory_item(InventoryItem {
            id: 8,
            name: "Towels".to_owned(),
            current_balance: 10,
            minimum_quantity: 2,
            maximum_quantity: 50,
        })
        .unwrap();
    hotel.receive_stock(8, 5).unwrap();
    hotel.issue_stock(8, 12).unwrap();
    assert_eq!(hotel.inventory_item(8).unwrap().current_balance, 3);
    assert_eq!(hotel.issue_stock(8, 4), Err(HomerError::InsufficientStock));
}
