#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, log, Env, Symbol, String, Address, symbol_short};

// Structure to store royalty token information
#[contracttype]
#[derive(Clone)]
pub struct RoyaltyToken {
    pub token_id: u64,
    pub song_title: String,
    pub artist: Address,
    pub total_shares: u64,
    pub available_shares: u64,
    pub price_per_share: u64,
    pub is_active: bool,
}

// Structure to track fan ownership
#[contracttype]
#[derive(Clone)]
pub struct FanOwnership {
    pub fan_address: Address,
    pub token_id: u64,
    pub shares_owned: u64,
}

// Mapping token_id to RoyaltyToken
#[contracttype]
pub enum TokenBook {
    Token(u64)
}

// Mapping for fan ownership (token_id + fan_address)
#[contracttype]
pub enum OwnershipBook {
    Ownership(u64, Address)
}

// Counter for generating unique token IDs
const TOKEN_COUNTER: Symbol = symbol_short!("TKN_CNT");

#[contract]
pub struct MusicRoyaltiesContract;

#[contractimpl]
impl MusicRoyaltiesContract {

    // Function 1: Musicians tokenize their song royalties
    pub fn create_royalty_token(
        env: Env, 
        artist: Address, 
        song_title: String, 
        total_shares: u64, 
        price_per_share: u64
    ) -> u64 {
        // Verify the artist is calling this function
        artist.require_auth();
        
        // Get and increment token counter
        let mut token_counter: u64 = env.storage().instance().get(&TOKEN_COUNTER).unwrap_or(0);
        token_counter += 1;
        
        // Create new royalty token
        let royalty_token = RoyaltyToken {
            token_id: token_counter,
            song_title: song_title.clone(),
            artist: artist.clone(),
            total_shares,
            available_shares: total_shares,
            price_per_share,
            is_active: true,
        };
        
        // Store the token
        env.storage().instance().set(&TokenBook::Token(token_counter), &royalty_token);
        env.storage().instance().set(&TOKEN_COUNTER, &token_counter);
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Royalty Token Created - ID: {}, Song: {}", token_counter, song_title);
        
        token_counter
    }

    // Function 2: Fans purchase royalty shares
    pub fn buy_shares(
        env: Env, 
        fan: Address, 
        token_id: u64, 
        shares_to_buy: u64
    ) {
        // Verify the fan is calling this function
        fan.require_auth();
        
        // Get the royalty token
        let mut token = Self::view_token(env.clone(), token_id);
        
        // Validate purchase
        if !token.is_active {
            log!(&env, "Token is not active!");
            panic!("Token is not active!");
        }
        
        if shares_to_buy > token.available_shares {
            log!(&env, "Not enough shares available!");
            panic!("Not enough shares available!");
        }
        
        // Update available shares
        token.available_shares -= shares_to_buy;
        
        // Get existing ownership or create new
        let mut ownership = Self::view_fan_ownership(env.clone(), token_id, fan.clone());
        ownership.fan_address = fan.clone();
        ownership.token_id = token_id;
        ownership.shares_owned += shares_to_buy;
        
        // Store updated data
        env.storage().instance().set(&TokenBook::Token(token_id), &token);
        env.storage().instance().set(&OwnershipBook::Ownership(token_id, fan.clone()), &ownership);
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Fan purchased {} shares of Token ID: {}", shares_to_buy, token_id);
    }

    // Function 3: View royalty token details
    pub fn view_token(env: Env, token_id: u64) -> RoyaltyToken {
        let key = TokenBook::Token(token_id);
        
        env.storage().instance().get(&key).unwrap_or(RoyaltyToken {
            token_id: 0,
            song_title: String::from_str(&env, "Not_Found"),
            artist: Address::from_string(&String::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF")),
            total_shares: 0,
            available_shares: 0,
            price_per_share: 0,
            is_active: false,
        })
    }

    // Function 4: View fan's ownership of a specific token
    pub fn view_fan_ownership(env: Env, token_id: u64, fan: Address) -> FanOwnership {
        let key = OwnershipBook::Ownership(token_id, fan.clone());
        
        env.storage().instance().get(&key).unwrap_or(FanOwnership {
            fan_address: fan,
            token_id,
            shares_owned: 0,
        })
    }
}