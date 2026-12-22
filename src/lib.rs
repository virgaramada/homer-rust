use std::collections::HashMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HomerError {
    InvalidDate(String),
    InvalidValue(&'static str),
    DuplicateRoom(u64),
    DuplicateReservation(u64),
    UnknownRoom(u64),
    UnknownReservation(u64),
    UnknownItem(u64),
    NoRooms,
    RoomCapacityExceeded(u64),
    RoomUnavailable(u64),
    InvalidReservationState,
    AlreadyCheckedOut,
    PaymentExceedsBalance,
    InsufficientStock,
    ArithmeticOverflow,
}

impl fmt::Display for HomerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidDate(value) => write!(f, "invalid date: {value}"),
            Self::InvalidValue(field) => write!(f, "invalid value for {field}"),
            Self::DuplicateRoom(id) => write!(f, "room {id} already exists"),
            Self::DuplicateReservation(id) => write!(f, "reservation {id} already exists"),
            Self::UnknownRoom(id) => write!(f, "unknown room {id}"),
            Self::UnknownReservation(id) => write!(f, "unknown reservation {id}"),
            Self::UnknownItem(id) => write!(f, "unknown inventory item {id}"),
            Self::NoRooms => write!(f, "a reservation must include at least one room"),
            Self::RoomCapacityExceeded(id) => {
                write!(f, "guest count exceeds room {id} capacity")
            }
            Self::RoomUnavailable(id) => write!(f, "room {id} is not available"),
            Self::InvalidReservationState => write!(f, "invalid reservation state transition"),
            Self::AlreadyCheckedOut => write!(f, "reservation has already checked out"),
            Self::PaymentExceedsBalance => write!(f, "payment exceeds the outstanding balance"),
            Self::InsufficientStock => write!(f, "inventory issue exceeds available stock"),
            Self::ArithmeticOverflow => write!(f, "amount exceeds supported range"),
        }
    }
}

impl std::error::Error for HomerError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Date {
    year: i32,
    month: u32,
    day: u32,
}

impl Date {
    pub fn parse(value: &str) -> Result<Self, HomerError> {
        let bytes = value.as_bytes();
        if bytes.len() != 10
            || bytes[4] != b'-'
            || bytes[7] != b'-'
            || !bytes
                .iter()
                .enumerate()
                .all(|(i, b)| i == 4 || i == 7 || b.is_ascii_digit())
        {
            return Err(HomerError::InvalidDate(value.to_owned()));
        }

        let year = value[0..4]
            .parse::<i32>()
            .map_err(|_| HomerError::InvalidDate(value.to_owned()))?;
        let month = value[5..7]
            .parse::<u32>()
            .map_err(|_| HomerError::InvalidDate(value.to_owned()))?;
        let day = value[8..10]
            .parse::<u32>()
            .map_err(|_| HomerError::InvalidDate(value.to_owned()))?;
        let max_day = match month {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 if Self::is_leap_year(year) => 29,
            2 => 28,
            _ => 0,
        };
        if year == 0 || day == 0 || day > max_day {
            return Err(HomerError::InvalidDate(value.to_owned()));
        }

        Ok(Self { year, month, day })
    }

    fn is_leap_year(year: i32) -> bool {
        year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
    }

    fn ordinal(self) -> i64 {
        let mut year = i64::from(self.year);
        let month = i64::from(self.month);
        let day = i64::from(self.day);
        year -= i64::from(month <= 2);
        let era = year.div_euclid(400);
        let year_of_era = year - era * 400;
        let shifted_month = month + if month > 2 { -3 } else { 9 };
        let day_of_year = (153 * shifted_month + 2) / 5 + day - 1;
        let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
        era * 146_097 + day_of_era
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Room {
    pub id: u64,
    pub number: String,
    pub capacity: u32,
    pub nightly_rate_cents: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GuestCount {
    pub adults: u32,
    pub children: u32,
    pub infants: u32,
}

impl GuestCount {
    fn total(self) -> u32 {
        self.adults
            .saturating_add(self.children)
            .saturating_add(self.infants)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReservationStatus {
    Reserved,
    CheckedIn,
    CheckedOut,
    Cancelled,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reservation {
    pub id: u64,
    pub customer_id: u64,
    pub code: String,
    pub checkin: Date,
    pub checkout: Date,
    pub guests: GuestCount,
    pub room_ids: Vec<u64>,
    pub status: ReservationStatus,
    pub room_charge_cents: u64,
    pub service_charge_cents: u64,
    pub payments_cents: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReservationRequest {
    pub id: u64,
    pub customer_id: u64,
    pub code: String,
    pub checkin: Date,
    pub checkout: Date,
    pub guests: GuestCount,
    pub room_ids: Vec<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Invoice {
    pub total_cents: u64,
    pub paid_cents: u64,
    pub balance_cents: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InventoryItem {
    pub id: u64,
    pub name: String,
    pub current_balance: u64,
    pub minimum_quantity: u64,
    pub maximum_quantity: u64,
}

#[derive(Debug, Default)]
pub struct Hotel {
    rooms: HashMap<u64, Room>,
    reservations: HashMap<u64, Reservation>,
    inventory: HashMap<u64, InventoryItem>,
}

impl Hotel {
    pub fn add_room(&mut self, room: Room) -> Result<(), HomerError> {
        if room.number.trim().is_empty() {
            return Err(HomerError::InvalidValue("room number"));
        }
        if room.capacity == 0 {
            return Err(HomerError::InvalidValue("room capacity"));
        }
        if self.rooms.contains_key(&room.id) {
            return Err(HomerError::DuplicateRoom(room.id));
        }
        if self
            .rooms
            .values()
            .any(|existing| existing.number == room.number)
        {
            return Err(HomerError::InvalidValue("duplicate room number"));
        }
        self.rooms.insert(room.id, room);
        Ok(())
    }

    pub fn book(&mut self, request: ReservationRequest) -> Result<&Reservation, HomerError> {
        let ReservationRequest {
            id,
            customer_id,
            code,
            checkin,
            checkout,
            guests,
            room_ids,
        } = request;
        if self.reservations.contains_key(&id) {
            return Err(HomerError::DuplicateReservation(id));
        }
        if checkout <= checkin {
            return Err(HomerError::InvalidValue("checkout date"));
        }
        if guests.adults == 0 {
            return Err(HomerError::InvalidValue("adult guest count"));
        }
        if room_ids.is_empty() {
            return Err(HomerError::NoRooms);
        }
        if room_ids
            .iter()
            .copied()
            .collect::<std::collections::HashSet<_>>()
            .len()
            != room_ids.len()
        {
            return Err(HomerError::InvalidValue("duplicate room assignment"));
        }

        let mut total_capacity = 0_u32;
        let mut room_charge_cents = 0_u64;
        for room_id in &room_ids {
            let room = self
                .rooms
                .get(room_id)
                .ok_or(HomerError::UnknownRoom(*room_id))?;
            if self.reservations.values().any(|existing| {
                existing.room_ids.contains(room_id)
                    && matches!(
                        existing.status,
                        ReservationStatus::Reserved | ReservationStatus::CheckedIn
                    )
                    && checkin < existing.checkout
                    && existing.checkin < checkout
            }) {
                return Err(HomerError::RoomUnavailable(*room_id));
            }
            total_capacity = total_capacity.saturating_add(room.capacity);
            room_charge_cents = room_charge_cents
                .checked_add(
                    room.nightly_rate_cents
                        .checked_mul((checkout.ordinal() - checkin.ordinal()) as u64)
                        .ok_or(HomerError::ArithmeticOverflow)?,
                )
                .ok_or(HomerError::ArithmeticOverflow)?;
        }
        if guests.total() > total_capacity {
            return Err(HomerError::RoomCapacityExceeded(room_ids[0]));
        }

        let reservation = Reservation {
            id,
            customer_id,
            code,
            checkin,
            checkout,
            guests,
            room_ids,
            status: ReservationStatus::Reserved,
            room_charge_cents,
            service_charge_cents: 0,
            payments_cents: 0,
        };
        self.reservations.insert(id, reservation);
        Ok(self.reservations.get(&id).expect("reservation inserted"))
    }

    pub fn check_in(&mut self, id: u64) -> Result<(), HomerError> {
        let reservation = self
            .reservations
            .get_mut(&id)
            .ok_or(HomerError::UnknownReservation(id))?;
        if reservation.status != ReservationStatus::Reserved {
            return Err(HomerError::InvalidReservationState);
        }
        reservation.status = ReservationStatus::CheckedIn;
        Ok(())
    }

    pub fn add_service_charge(&mut self, id: u64, amount_cents: u64) -> Result<(), HomerError> {
        if amount_cents == 0 {
            return Err(HomerError::InvalidValue("service charge"));
        }
        let reservation = self
            .reservations
            .get_mut(&id)
            .ok_or(HomerError::UnknownReservation(id))?;
        if reservation.status != ReservationStatus::CheckedIn {
            return Err(HomerError::InvalidReservationState);
        }
        reservation.service_charge_cents = reservation
            .service_charge_cents
            .checked_add(amount_cents)
            .ok_or(HomerError::ArithmeticOverflow)?;
        Ok(())
    }

    pub fn record_payment(&mut self, id: u64, amount_cents: u64) -> Result<(), HomerError> {
        if amount_cents == 0 {
            return Err(HomerError::InvalidValue("payment amount"));
        }
        let reservation = self
            .reservations
            .get_mut(&id)
            .ok_or(HomerError::UnknownReservation(id))?;
        if matches!(
            reservation.status,
            ReservationStatus::Cancelled | ReservationStatus::CheckedOut
        ) {
            return Err(HomerError::InvalidReservationState);
        }
        let total = reservation
            .room_charge_cents
            .checked_add(reservation.service_charge_cents)
            .ok_or(HomerError::ArithmeticOverflow)?;
        let balance = total.saturating_sub(reservation.payments_cents);
        if amount_cents > balance {
            return Err(HomerError::PaymentExceedsBalance);
        }
        reservation.payments_cents = reservation
            .payments_cents
            .checked_add(amount_cents)
            .ok_or(HomerError::ArithmeticOverflow)?;
        Ok(())
    }

    pub fn check_out(&mut self, id: u64) -> Result<Invoice, HomerError> {
        let reservation = self
            .reservations
            .get_mut(&id)
            .ok_or(HomerError::UnknownReservation(id))?;
        if reservation.status == ReservationStatus::CheckedOut {
            return Err(HomerError::AlreadyCheckedOut);
        }
        if reservation.status != ReservationStatus::CheckedIn {
            return Err(HomerError::InvalidReservationState);
        }
        let total_cents = reservation
            .room_charge_cents
            .checked_add(reservation.service_charge_cents)
            .ok_or(HomerError::ArithmeticOverflow)?;
        reservation.status = ReservationStatus::CheckedOut;
        Ok(Invoice {
            total_cents,
            paid_cents: reservation.payments_cents,
            balance_cents: total_cents.saturating_sub(reservation.payments_cents),
        })
    }

    pub fn cancel(&mut self, id: u64) -> Result<(), HomerError> {
        let reservation = self
            .reservations
            .get_mut(&id)
            .ok_or(HomerError::UnknownReservation(id))?;
        if reservation.status != ReservationStatus::Reserved {
            return Err(HomerError::InvalidReservationState);
        }
        reservation.status = ReservationStatus::Cancelled;
        Ok(())
    }

    pub fn add_inventory_item(&mut self, item: InventoryItem) -> Result<(), HomerError> {
        if item.name.trim().is_empty() {
            return Err(HomerError::InvalidValue("inventory item name"));
        }
        if item.minimum_quantity > item.maximum_quantity {
            return Err(HomerError::InvalidValue("inventory quantity limits"));
        }
        if self.inventory.contains_key(&item.id) {
            return Err(HomerError::InvalidValue("duplicate inventory item"));
        }
        self.inventory.insert(item.id, item);
        Ok(())
    }

    pub fn receive_stock(&mut self, item_id: u64, quantity: u64) -> Result<(), HomerError> {
        if quantity == 0 {
            return Err(HomerError::InvalidValue("received quantity"));
        }
        let item = self
            .inventory
            .get_mut(&item_id)
            .ok_or(HomerError::UnknownItem(item_id))?;
        item.current_balance = item
            .current_balance
            .checked_add(quantity)
            .ok_or(HomerError::ArithmeticOverflow)?;
        Ok(())
    }

    pub fn issue_stock(&mut self, item_id: u64, quantity: u64) -> Result<(), HomerError> {
        if quantity == 0 {
            return Err(HomerError::InvalidValue("issued quantity"));
        }
        let item = self
            .inventory
            .get_mut(&item_id)
            .ok_or(HomerError::UnknownItem(item_id))?;
        if quantity > item.current_balance {
            return Err(HomerError::InsufficientStock);
        }
        item.current_balance -= quantity;
        Ok(())
    }

    pub fn reservation(&self, id: u64) -> Option<&Reservation> {
        self.reservations.get(&id)
    }

    pub fn inventory_item(&self, id: u64) -> Option<&InventoryItem> {
        self.inventory.get(&id)
    }
}
