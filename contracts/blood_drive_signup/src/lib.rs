#![no_std]

//! # Blood Drive Signup Contract
//!
//! A Soroban smart contract that coordinates community blood drives on the
//! Stellar network. A coordinator opens a drive event with a defined location
//! and capacity, donors sign up declaring their blood type, and the
//! coordinator confirms attendance after the event. Capacity is enforced
//! on-chain so a drive cannot be over-booked, and every state-changing call
//! is bound to a Stellar account via `require_auth()`.

use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, Symbol};

/// On-chain record of a single blood drive event.
#[contracttype]
#[derive(Clone, Debug)]
pub struct DriveInfo {
    /// Address that opened the drive; only this address may confirm attendance.
    pub coordinator: Address,
    /// Free-form location label (e.g. "NYC_HALL_A").
    pub location: Symbol,
    /// Maximum number of donors that may sign up.
    pub capacity: u32,
    /// Current number of confirmed signups.
    pub signup_count: u32,
}

/// Storage key used by the contract. Splitting signups and attendance by
/// `(drive_id, donor)` keeps per-donor lookups and updates cheap.
#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    /// Metadata for a drive.
    Drive(u64),
    /// Blood type declared by `donor` when signing up to `drive_id`.
    Signup(u64, Address),
    /// Attendance flag for `donor` at `drive_id`.
    Attended(u64, Address),
}

#[contract]
pub struct BloodDriveSignup;

#[contractimpl]
impl BloodDriveSignup {
    /// Open a new blood drive event.
    ///
    /// `coordinator` must authorize the call. Reverts if a drive with the
    /// same `drive_id` already exists or if `capacity` is zero.
    pub fn open_drive(
        env: Env,
        coordinator: Address,
        drive_id: u64,
        location: Symbol,
        capacity: u32,
    ) {
        coordinator.require_auth();

        if capacity == 0 {
            panic!("capacity must be greater than zero");
        }

        let key = DataKey::Drive(drive_id);
        if env.storage().instance().get::<_, DriveInfo>(&key).is_some() {
            panic!("drive already exists");
        }

        let drive = DriveInfo {
            coordinator: coordinator.clone(),
            location,
            capacity,
            signup_count: 0,
        };

        env.storage().instance().set(&key, &drive);
    }

    /// Sign a donor up for a drive.
    ///
    /// `donor` must authorize the call. Reverts if the drive does not exist,
    /// the donor has already signed up, the drive is full, or the donor is
    /// the drive's own coordinator.
    pub fn sign_up(env: Env, donor: Address, drive_id: u64, blood_type: Symbol) {
        donor.require_auth();

        let key = DataKey::Drive(drive_id);
        let mut drive: DriveInfo = env
            .storage()
            .instance()
            .get(&key)
            .expect("drive not found");

        if drive.coordinator == donor {
            panic!("coordinator cannot sign up for their own drive");
        }

        let signup_key = DataKey::Signup(drive_id, donor.clone());
        if env
            .storage()
            .instance()
            .get::<_, Symbol>(&signup_key)
            .is_some()
        {
            panic!("donor already signed up");
        }

        if drive.signup_count >= drive.capacity {
            panic!("drive is full");
        }

        env.storage().instance().set(&signup_key, &blood_type);
        drive.signup_count += 1;
        env.storage().instance().set(&key, &drive);
    }

    /// Mark a donor as having attended the drive.
    ///
    /// Only the original coordinator of the drive may call this, and the
    /// donor must already be signed up.
    pub fn confirm_attendance(env: Env, coordinator: Address, drive_id: u64, donor: Address) {
        coordinator.require_auth();

        let key = DataKey::Drive(drive_id);
        let drive: DriveInfo = env
            .storage()
            .instance()
            .get(&key)
            .expect("drive not found");

        if drive.coordinator != coordinator {
            panic!("only the drive coordinator can confirm attendance");
        }

        let signup_key = DataKey::Signup(drive_id, donor.clone());
        if env
            .storage()
            .instance()
            .get::<_, Symbol>(&signup_key)
            .is_none()
        {
            panic!("donor has not signed up for this drive");
        }

        let attended_key = DataKey::Attended(drive_id, donor);
        env.storage().instance().set(&attended_key, &true);
    }

    /// Return the current number of donors signed up for `drive_id`.
    pub fn signup_count(env: Env, drive_id: u64) -> u32 {
        let key = DataKey::Drive(drive_id);
        let drive: DriveInfo = env
            .storage()
            .instance()
            .get(&key)
            .expect("drive not found");
        drive.signup_count
    }

    /// Return whether `drive_id` has reached its declared capacity.
    pub fn is_full(env: Env, drive_id: u64) -> bool {
        let key = DataKey::Drive(drive_id);
        let drive: DriveInfo = env
            .storage()
            .instance()
            .get(&key)
            .expect("drive not found");
        drive.signup_count >= drive.capacity
    }

    /// Return the on-chain metadata for a drive.
    pub fn get_drive(env: Env, drive_id: u64) -> DriveInfo {
        let key = DataKey::Drive(drive_id);
        env.storage()
            .instance()
            .get(&key)
            .expect("drive not found")
    }

    /// Return whether a donor was confirmed as attended for a drive.
    pub fn has_attended(env: Env, drive_id: u64, donor: Address) -> bool {
        let attended_key = DataKey::Attended(drive_id, donor);
        env.storage()
            .instance()
            .get::<_, bool>(&attended_key)
            .unwrap_or(false)
    }

    /// Return the blood type the donor declared when signing up.
    pub fn blood_type_of(env: Env, drive_id: u64, donor: Address) -> Symbol {
        let signup_key = DataKey::Signup(drive_id, donor);
        env.storage()
            .instance()
            .get::<_, Symbol>(&signup_key)
            .expect("donor has not signed up for this drive")
    }
}
