#![no_std]

use soroban_sdk::{
    contract, contractimpl, contracttype, Address, Env, Vec,
};

// =============================
// Data Structures
// =============================

#[contracttype]
#[derive(Clone)]
pub struct Trip {
    pub owner: Address,
    pub participants: Vec<Address>,
    pub total_cost: i128,
}

#[contracttype]
pub enum DataKey {
    Trip(u64),
    TripCount,
}

// =============================
// Contract Definition
// =============================

#[contract]
pub struct FuelSplitContract;

// =============================
// Contract Implementation
// =============================

#[contractimpl]
impl FuelSplitContract {

    // Create a new trip
    pub fn create_trip(env: Env, owner: Address) -> u64 {
        owner.require_auth();

        let mut count: u64 = env
            .storage()
            .instance()
            .get(&DataKey::TripCount)
            .unwrap_or(0);

        count += 1;

        let trip = Trip {
            owner: owner.clone(),
            participants: Vec::new(&env),
            total_cost: 0,
        };

        env.storage().instance().set(&DataKey::Trip(count), &trip);
        env.storage().instance().set(&DataKey::TripCount, &count);

        count
    }

    // Add participant (only owner can add)
    pub fn add_participant(env: Env, trip_id: u64, user: Address) {
        let mut trip: Trip = env
            .storage()
            .instance()
            .get(&DataKey::Trip(trip_id))
            .expect("Trip not found");

        // Only owner can add participants
        trip.owner.require_auth();

        // Avoid duplicates
        for p in trip.participants.iter() {
            if p == user {
                panic!("Participant already exists");
            }
        }

        trip.participants.push_back(user);

        env.storage().instance().set(&DataKey::Trip(trip_id), &trip);
    }

    // Add fuel cost (any participant can add)
    pub fn add_cost(env: Env, trip_id: u64, amount: i128, caller: Address) {
        caller.require_auth();

        let mut trip: Trip = env
            .storage()
            .instance()
            .get(&DataKey::Trip(trip_id))
            .expect("Trip not found");

        // Check if caller is a participant or owner
        let mut is_allowed = false;

        if trip.owner == caller {
            is_allowed = true;
        } else {
            for p in trip.participants.iter() {
                if p == caller {
                    is_allowed = true;
                }
            }
        }

        if !is_allowed {
            panic!("Not authorized");
        }

        trip.total_cost += amount;

        env.storage().instance().set(&DataKey::Trip(trip_id), &trip);
    }

    // Calculate split per person
    pub fn split_cost(env: Env, trip_id: u64) -> i128 {
        let trip: Trip = env
            .storage()
            .instance()
            .get(&DataKey::Trip(trip_id))
            .expect("Trip not found");

        let mut count: i128 = trip.participants.len() as i128;

        // Include owner in split
        count += 1;

        if count == 0 {
            return 0;
        }

        trip.total_cost / count
    }

    // Get trip details
    pub fn get_trip(env: Env, trip_id: u64) -> Trip {
        env.storage()
            .instance()
            .get(&DataKey::Trip(trip_id))
            .expect("Trip not found")
    }
}
