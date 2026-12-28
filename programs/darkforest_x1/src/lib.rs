use anchor_lang::prelude::*;
use anchor_lang::system_program;

declare_id!("8j2QUrCtkB6kDT9mn4WvuSoQwcmdSonCspWtADzg9WJ2");

// ─── Constants ───────────────────────────────────────────────────────────────

pub const ENTRY_FEE_LAMPORTS: u64 = 2_230_000;
pub const INITIAL_SILVER: u64 = 10_000; // Starting silver for new players // ~0.00223 XNT — covers prize pool rent (40% = 892k ≥ 890,880 minimum)
pub const MINIMUM_RENT_EXEMPT: u64 = 890_880; // Min lamports for 0-byte System-owned account
pub const HOUSE_PCT: u64 = 60;
pub const PRIZE_PCT: u64 = 40;
pub const TREASURY: &str = "TiPy76viRMRTcKsZMfNp9enh2cCfaUXg3LPdjtpmBDu";

pub const MOVE_FEE_BASE: u64 = 50_000_000; // 0.05 XNT
pub const ROUND_DURATION_SECONDS: i64 = 30 * 24 * 60 * 60; // 30 days
pub const LOCK_PERIOD_SECONDS: i64 = 10 * 60; // 10 min before round end
pub const MAX_PLANETS_PER_PLAYER: u8 = 50;
pub const UNIVERSE_SIZE: u64 = 1_000_000;
pub const PERMADATA_PROGRAM: &str = "ECgaMEwH4KLSz3awDo1vz84mSrx5n6h1ZCrbmunB5UxB";
pub const MAX_ARRIVAL_WINDOW_SECONDS: i64 = 7 * 24 * 60 * 60; // 7 days
pub const ENTRY_WINDOW_SECONDS: i64 = 7 * 24 * 60 * 60; // 7 days — entry closes after Day 7

/// Rent charged per move to cover the immutable MoveRecord PDA (~0.002 XNT)
pub const MOVE_RECORD_RENT_LAMPORTS: u64 = 2_000_000;

// ─── Stealth Mode Constants ───────────────────────────────────────────────────

pub const STEALTH_DURATION_SECONDS: i64 = 48 * 60 * 60; // 48 hours
pub const LIGHT_PERIOD_1_SECONDS: i64 = 3 * 24 * 60 * 60;  // 3 days
pub const LIGHT_PERIOD_2_SECONDS: i64 = 3 * 24 * 60 * 60;
pub const LIGHT_PERIOD_3_SECONDS: i64 = 3 * 24 * 60 * 60;
pub const LIGHT_PERIOD_4_SECONDS: i64 = 3 * 24 * 60 * 60;
pub const LIGHT_PERIOD_FINAL_SECONDS: i64 = 7 * 24 * 60 * 60; // 7 days
pub const STEALTH_MOVE_MULTIPLIER: u64 = 15; // 1.5x move fees during dark (x10 = basis)

// Base population / silver values per planet level
pub const BASE_POPULATION_CAP: u64 = 1_000;
pub const BASE_DEFENSE: u64 = 100;
pub const BASE_SILVER: u64 = 5_000; // Starting silver on home planet — covers initial upgrades + prospecting
// Planet speed (distance units per second) — used for travel time calc
pub const BASE_SPEED: u64 = 100;

// ─── Prospecting Constants ───────────────────────────────────────────────────
pub const MAX_PROSPECTS: u8 = 5;
pub const PROSPECT_SILVER_COST: u64 = 500;
pub const PROSPECT_SILVER_CAPACITY_INCREASE: u64 = 1000;
pub const PROSPECT_SILVER_PER_SEC: u64 = 1;

// ─── Boost Constants ─────────────────────────────────────────────────────────
pub const MAX_ACTIVE_BOOSTS: u8 = 4;
pub const BOOST_COST_SPEED: u64 = 200;
pub const BOOST_COST_RANGE: u64 = 200;
pub const BOOST_COST_DEFENSE: u64 = 300;
pub const BOOST_COST_TRADE: u64 = 250;
pub const BOOST_DURATION_SECONDS: i64 = 3600; // 1 hour

// ─── Artifact Constants ──────────────────────────────────────────────────────
pub const ARTIFACT_DISCOVER_COST: u64 = 1000;
pub const DISCOVERY_BASE_CHANCE: u64 = 5; // 5% base chance per attempt

// ─── Upgrade Branch Constants ────────────────────────────────────────────────
pub const UPGRADE_BRANCHES: u8 = 4;  // Defense(0), Range(1), Speed(2), Trade(3)
pub const UPGRADE_LEVELS: u8 = 4;    // Level 0-3 (max 3)

// ─── Wormhole Constants ──────────────────────────────────────────────────────
pub const WORMHOLE_SILVER_COST: u64 = 500;

// ─── Error Codes ─────────────────────────────────────────────────────────────



#[derive(Accounts)]
pub struct DrainPrizePool<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    /// CHECK: prize pool PDA
    #[account(mut)]
    pub prize_pool: AccountInfo<'info>,
    pub round: Box<Account<'info, RoundState>>,
    pub system_program: Program<'info, System>,
}
#[error_code]
pub enum DFError {
    #[msg("Round is not active")]
    RoundNotActive,
    #[msg("Round is in lock period — no new attacks")]
    RoundLocked,
    #[msg("Round has not ended yet")]
    RoundNotEnded,
    #[msg("Round already finalized")]
    AlreadyFinalized,
    #[msg("Unauthorized")]
    Unauthorized,
    #[msg("Planet already owned")]
    PlanetAlreadyOwned,
    #[msg("Planet coordinates out of bounds")]
    OutOfBounds,
    #[msg("Insufficient population")]
    InsufficientPopulation,
    #[msg("Fleet has not arrived yet")]
    FleetNotArrived,
    #[msg("Prize already claimed")]
    AlreadyClaimed,
    #[msg("Invalid rank")]
    InvalidRank,
    #[msg("Invalid upgrade type")]
    InvalidUpgradeType,
    #[msg("Insufficient silver")]
    InsufficientSilver,
    #[msg("Invalid population percentage")]
    InvalidPopulationPct,
    #[msg("Not the fleet owner")]
    NotFleetOwner,
    #[msg("Round not finalized")]
    NotFinalized,
    #[msg("Fleet already revealed")]
    FleetAlreadyRevealed,
    #[msg("Invalid reveal — hash mismatch")]
    InvalidReveal,
    #[msg("Arrival time out of valid range")]
    ArrivalTimeInvalid,
    #[msg("Move hash is required during stealth mode")]
    MoveHashRequired,
    #[msg("Final reveal has not been triggered yet")]
    FinalRevealNotTriggered,
    #[msg("Too early to trigger final reveal (day 29 not reached)")]
    TooEarlyForReveal,
    #[msg("Final reveal already triggered")]
    FinalRevealAlreadyTriggered,
    #[msg("Entry window closed — join next round")]
    EntryWindowClosed,
    /// Security: move submitted in the same slot as previous — replay/double-spend blocked
    #[msg("Move submitted in same slot as previous move — replay detected")]
    MoveReplayDetected,
    // ─── Prospecting errors ─────────────────────────────────────────────────
    #[msg("Maximum number of prospects reached for this planet")]
    MaxProspectsReached,
    // ─── Boost errors ──────────────────────────────────────────────────────
    #[msg("Invalid boost type")]
    InvalidBoostType,
    #[msg("Maximum active boosts reached")]
    MaxBoostsActive,
    // ─── Artifact errors ───────────────────────────────────────────────────
    #[msg("Artifact already discovered on this planet")]
    ArtifactAlreadyDiscovered,
    #[msg("No artifact found on this planet")]
    NoArtifactFound,
    #[msg("Artifact already equipped")]
    ArtifactAlreadyEquipped,
    #[msg("Artifact not equipped")]
    ArtifactNotEquipped,
    // ─── Planet Type / Wormhole / Range errors ─────────────────────────────
    #[msg("Fleet destination is out of range")]
    OutOfRange,
    #[msg("Invalid upgrade branch (must be 0-3)")]
    InvalidBranch,
    #[msg("Upgrade already at max level for this branch")]
    MaxUpgradeLevel,
    #[msg("Hat string too long (max 32 bytes)")]
    HatTooLong,
    #[msg("Planet type must be SpacetimeRip to create a wormhole")]
    NotSpacetimeRip,
    #[msg("Both planets must be owned by the same player")]
    WormholeOwnerMismatch,
    #[msg("A wormhole already exists between these two planets")]
    WormholeAlreadyExists,
    #[msg("Cannot create wormhole between the same planet")]
    WormholeSamePlanet,
}

// ─── Planet Types ─────────────────────────────────────────────────────────────

#[derive(AnchorSerialize, AnchorDeserialize, Clone, PartialEq, Eq, Debug)]
pub enum PlanetType {
    Standard = 0,
    Foundry = 1,       // Can discover artifacts
    Mine = 2,          // Silver boost + faster growth
    TradingPost = 3,   // Trade routes, income bonus
    Quasar = 4,        // High energy, fast fleet
    AsteroidField = 5, // Defense bonus, harder to capture
    SpacetimeRip = 6,  // Rare: wormhole capable
}

/// Weighted random selection for planet type assignment.
/// Weights: 60% Standard, 10% each Foundry/Mine/TradingPost, 5% each Quasar/AsteroidField, 1% SpacetimeRip
pub fn roll_planet_type(seed: u64) -> PlanetType {
    let roll = seed % 100;
    if roll < 60 {
        PlanetType::Standard
    } else if roll < 70 {
        PlanetType::Foundry
    } else if roll < 80 {
        PlanetType::Mine
    } else if roll < 90 {
        PlanetType::TradingPost
    } else if roll < 95 {
        PlanetType::Quasar
    } else if roll < 99 {
        PlanetType::AsteroidField
    } else {
        PlanetType::SpacetimeRip
    }
}

/// Default range per planet type (distance units for fleet travel)
pub fn default_range_for_type(pt: &PlanetType) -> u64 {
    match pt {
        PlanetType::Standard => 50_000,
        PlanetType::Foundry => 40_000,
        PlanetType::Mine => 30_000,
        PlanetType::TradingPost => 60_000,
        PlanetType::Quasar => 80_000,
        PlanetType::AsteroidField => 25_000,
        PlanetType::SpacetimeRip => 100_000,
    }
}

// ─── Helper Functions ─────────────────────────────────────────────────────────

pub fn calculate_move_fee(moves_so_far: u32) -> u64 {
    let tier: u64 = match moves_so_far {
        0..=99 => 1,
        100..=199 => 2,
        200..=299 => 4,
        300..=399 => 8,
        400..=499 => 16,
        _ => 32,
    };
    MOVE_FEE_BASE * tier
}

pub fn planet_id_from_coords(x: u64, y: u64) -> u64 {
    // Simple hash: combine x and y into a single u64
    let mut hash = x.wrapping_mul(1_000_003).wrapping_add(y);
    hash ^= hash >> 33;
    hash = hash.wrapping_mul(0xff51afd7ed558ccd);
    hash ^= hash >> 33;
    hash = hash.wrapping_mul(0xc4ceb9fe1a85ec53);
    hash ^= hash >> 33;
    hash
}

/// Euclidean distance squared (avoids sqrt, use for comparison)
pub fn distance_squared(x1: u64, y1: u64, x2: u64, y2: u64) -> u64 {
    let dx = if x1 > x2 { x1 - x2 } else { x2 - x1 };
    let dy = if y1 > y2 { y1 - y2 } else { y2 - y1 };
    dx.saturating_mul(dx).saturating_add(dy.saturating_mul(dy))
}

/// Returns true if the given timestamp falls within a DARK (stealth) period
/// Dark periods: days 3-5, 8-10, 13-15, 18-20, 27-29 (relative to round start)
pub fn is_stealth_mode(round_start: i64, now: i64) -> bool {
    let elapsed = now - round_start;
    if elapsed < 0 {
        return false;
    }
    let day = elapsed / 86400;
    matches!(day, 3..=4 | 8..=9 | 13..=14 | 18..=19 | 27..=28)
}

/// Returns true if we are in the FINAL dark period (days 27-29)
pub fn is_final_stealth(round_start: i64, now: i64) -> bool {
    let elapsed = now - round_start;
    if elapsed < 0 {
        return false;
    }
    let day = elapsed / 86400;
    matches!(day, 27..=28)
}

/// Integer sqrt (floor)
pub fn isqrt(n: u64) -> u64 {
    if n == 0 {
        return 0;
    }
    let mut x = n;
    let mut y = (x + 1) / 2;
    while y < x {
        x = y;
        y = (x + n / x) / 2;
    }
    x
}

// ─── Boost / Artifact Enums & Structs ────────────────────────────────────────

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, Debug, PartialEq)]
pub enum BoostType {
    Speed = 0,
    Range = 1,
    Defense = 2,
    Trade = 3,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy)]
pub struct Boost {
    pub boost_type: BoostType,
    pub applied_at: i64,
    pub duration: i64,
}

impl Boost {
    pub const LEN: usize = 1 + 8 + 8; // 17 bytes
}

impl Default for Boost {
    fn default() -> Self {
        Self {
            boost_type: BoostType::Speed,
            applied_at: 0,
            duration: 0,
        }
    }
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, Debug, PartialEq)]
pub enum Rarity {
    Common = 0,
    Uncommon = 1,
    Rare = 2,
    Epic = 3,
    Legendary = 4,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, Debug, PartialEq)]
pub enum ArtifactType {
    PhotoidCannon = 0,
    BloomFilter = 1,
    BlackDomain = 2,
    PinkSuit = 3,
    CelestialWard = 4,
    Seeker = 5,
    Leech = 6,
    VoidCrystal = 7,
    StellarAmplifier = 8,
    TimeDilator = 9,
    SingularityCore = 10,
    DarkMatterShield = 11,
    WormholeKey = 12,
    SolarMirror = 13,
    EntropyCatalyst = 14,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy)]
pub struct Artifact {
    pub artifact_type: ArtifactType,
    pub rarity: Rarity,
    pub planet_id: u64,
    pub equipped: bool,
    pub discovered_at: i64,
}

impl Artifact {
    pub const LEN: usize = 1 + 1 + 8 + 1 + 8; // 19 bytes for the value
    // Option<Artifact> adds 1 byte discriminator = 20 bytes total
    pub const OPTION_LEN: usize = 1 + Self::LEN;
}

// ─── Boost / Artifact Helpers ─────────────────────────────────────────────────

/// Check if a boost is still active at the given timestamp
pub fn is_boost_active(boost: &Boost, now: i64) -> bool {
    boost.applied_at > 0 && (now.saturating_sub(boost.applied_at)) < boost.duration
}

/// Calculate current silver including passive growth since last_prospect_time
pub fn calculate_current_silver(planet: &PlanetState, now: i64) -> u64 {
    if planet.silver_per_sec == 0 || planet.last_prospect_time == 0 {
        return planet.silver;
    }
    let elapsed = (now.saturating_sub(planet.last_prospect_time)).max(0) as u64;
    let growth = elapsed.saturating_mul(planet.silver_per_sec);
    planet.silver.saturating_add(growth).min(planet.silver_capacity)
}

/// Calculate current population including passive regrowth
pub fn calculate_current_population(planet: &PlanetState, now: i64) -> u64 {
    // Population regrows toward cap: 1 pop per 10 seconds
    if planet.last_updated == 0 {
        return planet.population;
    }
    let elapsed = (now.saturating_sub(planet.last_updated)).max(0) as u64;
    let regen = elapsed / 10;
    planet.population.saturating_add(regen).min(planet.population_cap)
}

/// Get defense multiplier from active boosts (100-based: 100 = 1.0x)
pub fn get_boost_defense_multiplier(boosts: &[Boost; 4], num_active: u8, now: i64) -> u64 {
    let mut multiplier: u64 = 100;
    for i in 0..(num_active.min(4) as usize) {
        if !is_boost_active(&boosts[i], now) {
            continue;
        }
        if boosts[i].boost_type == BoostType::Defense {
            multiplier = multiplier.saturating_add(25); // +25% per defense boost
        }
    }
    multiplier
}

/// Pick a random artifact type from a seed
pub fn roll_artifact_type(seed: u64) -> ArtifactType {
    match (seed >> 8) % 15 {
        0 => ArtifactType::PhotoidCannon,
        1 => ArtifactType::BloomFilter,
        2 => ArtifactType::BlackDomain,
        3 => ArtifactType::PinkSuit,
        4 => ArtifactType::CelestialWard,
        5 => ArtifactType::Seeker,
        6 => ArtifactType::Leech,
        7 => ArtifactType::VoidCrystal,
        8 => ArtifactType::StellarAmplifier,
        9 => ArtifactType::TimeDilator,
        10 => ArtifactType::SingularityCore,
        11 => ArtifactType::DarkMatterShield,
        12 => ArtifactType::WormholeKey,
        13 => ArtifactType::SolarMirror,
        _ => ArtifactType::EntropyCatalyst,
    }
}

/// Pick a random rarity from a seed
pub fn roll_rarity(seed: u64) -> Rarity {
    let roll = (seed >> 16) % 100;
    if roll < 50 {
        Rarity::Common
    } else if roll < 75 {
        Rarity::Uncommon
    } else if roll < 90 {
        Rarity::Rare
    } else if roll < 98 {
        Rarity::Epic
    } else {
        Rarity::Legendary
    }
}

// ─── Account Structures ───────────────────────────────────────────────────────

#[account]
pub struct RoundState {
    pub round_id: u64,
    pub admin: Pubkey,
    pub start_time: i64,
    pub end_time: i64,
    pub total_entries: u32,
    pub prize_pool: u64,
    pub house_collected: u64,
    pub move_fees_collected: u64,
    pub is_active: bool,
    pub is_finalized: bool,
    pub stealth_mode_active: bool,
    pub final_stealth_triggered: bool,
    pub entry_deadline: i64, // start_time + 7 days
    pub fog_end_time: i64,   // when forced fog reveal becomes permissionless
    pub game_pubkey: [u8; 32], // x25519 public key for encrypting fleet destinations
    pub bump: u8,
}

impl RoundState {
    // 8 disc + 8 round_id + 32 admin + 8 start_time + 8 end_time + 4 total_entries
    // + 8 prize_pool + 8 house_collected + 8 move_fees_collected
    // + 1 is_active + 1 is_finalized + 1 stealth_mode_active + 1 final_stealth_triggered
    // + 8 entry_deadline + 8 fog_end_time + 32 game_pubkey + 1 bump
    pub const LEN: usize = 8 + 8 + 32 + 8 + 8 + 4 + 8 + 8 + 8 + 1 + 1 + 1 + 1 + 8 + 8 + 32 + 1;
}

#[account]
pub struct PlayerState {
    pub wallet: Pubkey,
    pub round_id: u64,
    pub home_planet_id: u64,
    pub score: u64,
    pub moves_this_round: u32,
    pub silver: u64,
    pub has_claimed: bool,
    pub bump: u8,
}

impl PlayerState {
    pub const LEN: usize = 8 + 32 + 8 + 8 + 8 + 4 + 8 + 1 + 1;
}

#[account]
pub struct PlanetState {
    pub planet_id: u64,
    pub owner: Pubkey,
    pub level: u8,
    pub population: u64,
    pub population_cap: u64,
    pub silver: u64,
    pub silver_capacity: u64,
    pub silver_per_sec: u64,
    pub defense: u64,
    pub last_updated: i64,
    pub last_prospect_time: i64,
    pub is_home: bool,
    pub round_id: u64,
    pub coord_x: u64,
    pub coord_y: u64,
    pub prospect_count: u8,
    pub active_boosts: [Boost; 4],
    pub num_active_boosts: u8,
    pub artifact: Option<Artifact>,
    pub planet_type: PlanetType,
    pub upgrade_levels: [u8; 4],
    pub range: u64,
    pub hat: String,
    pub bump: u8,
}

impl PlanetState {
    // 8 disc + 8 planet_id + 32 owner + 1 level + 8 population + 8 population_cap
    // + 8 silver + 8 silver_capacity + 8 silver_per_sec + 8 defense
    // + 8 last_updated + 8 last_prospect_time + 1 is_home + 8 round_id
    // + 8 coord_x + 8 coord_y + 1 prospect_count + 68 active_boosts[4]
    // + 1 num_active_boosts + 20 artifact(Option<Artifact>)
    // + 1 planet_type + 4 upgrade_levels[4] + 8 range + 36 hat(4+32) + 1 bump
    pub const LEN: usize = 8 + 8 + 32 + 1 + 8 + 8 + 8 + 8 + 8 + 8
        + 8 + 8 + 1 + 8 + 8 + 8 + 1 + 68 + 1 + 20
        + 1 + 4 + 8 + 36 + 1;
}

#[account]
pub struct InFlightFleet {
    pub fleet_id: u64,
    pub owner: Pubkey,
    pub from_planet: u64,
    // to_planet intentionally omitted — destination hidden until reveal
    pub population: u64,
    pub departure_time: i64,
    pub arrival_time: i64,
    pub round_id: u64,
    pub move_hash: [u8; 32],  // SHA256 commitment: hash(to_planet_id || departure_time || owner)
    pub is_revealed: bool,
    pub is_expired: bool,
    pub revealed_to_planet_id: u64,
    pub encrypted_destination: [u8; 32], // x25519 encrypted destination for admin decryption
    pub bump: u8,
}

impl InFlightFleet {
    // 8 disc + 8 fleet_id + 32 owner + 8 from_planet + 8 population
    // + 8 departure_time + 8 arrival_time + 8 round_id + 32 move_hash
    // + 1 is_revealed + 1 is_expired + 8 revealed_to_planet_id + 32 encrypted_destination + 1 bump
    pub const LEN: usize = 8 + 8 + 32 + 8 + 8 + 8 + 8 + 8 + 32 + 1 + 1 + 8 + 32 + 1;
}

/// ─── Security: Move Nonce (Vulnerability 2 — Double-spend / Replay Protection) ───
///
/// One PDA per player per round. Tracks the slot of the player's last move.
/// Each new move MUST be submitted in a strictly later slot — same-slot submits are rejected.
/// Seeds: [b"nonce", round_id.le_bytes, player_pubkey]
#[account]
pub struct MoveNonce {
    pub round_id: u64,
    pub player: Pubkey,
    /// Slot of the last accepted move. New moves must have Clock::get()?.slot > last_move_slot.
    pub last_move_slot: u64,
    pub bump: u8,
}

impl MoveNonce {
    // 8 disc + 8 round_id + 32 player + 8 last_move_slot + 1 bump
    pub const LEN: usize = 8 + 8 + 32 + 8 + 1;
}

/// ─── Move Registry PDA (Vulnerability 3 + Task 2) ───────────────────────────
///
/// Immutable, program-owned record of every move. Created at launch_fleet time.
/// Close authority: NONE — player cannot close this account. Ever.
/// Even if the player closes their PermaData store, this record persists forever.
/// PermaData is advisory (replay history), but THIS is the source of game truth.
///
/// Seeds: [b"move_record", round_id.le_bytes, player_pubkey, move_index.le_bytes]
#[account]
pub struct MoveRecord {
    pub round_id: u64,
    pub player: Pubkey,
    /// Sequential move number for this player this round (0-indexed)
    pub move_index: u32,
    /// Same commitment hash as the fleet — SHA256(to_planet_id || departure_time || owner)
    pub move_hash: [u8; 32],
    pub from_planet_id: u64,
    pub population_sent: u64,
    pub departure_time: i64,
    /// True if this move was launched during a stealth/fog period
    pub is_fog_move: bool,
    /// Pointer to PermaData stamp (for replay) — SystemProgram::id() if none submitted
    pub perma_store_key: Pubkey,
    /// Slot at which this record was written (for ordering / dedup verification)
    pub slot: u64,
    pub bump: u8,
}

impl MoveRecord {
    // 8 disc + 8 + 32 + 4 + 32 + 8 + 8 + 8 + 1 + 32 + 8 + 1 = 150 bytes
    pub const LEN: usize = 8 + 8 + 32 + 4 + 32 + 8 + 8 + 8 + 1 + 32 + 8 + 1;
}

/// ─── Wormhole Pair PDA ──────────────────────────────────────────────────────
///
/// Links two planets owned by the same player for instant travel.
/// Created only from a SpacetimeRip planet.
/// Seeds: [b"wormhole", round_id.le_bytes, planet_a_sorted, planet_b_sorted]
#[account]
pub struct WormholePair {
    pub planet_a: Pubkey,
    pub planet_b: Pubkey,
    pub owner: Pubkey,
    pub round_id: u64,
    pub active: bool,
    pub bump: u8,
}

impl WormholePair {
    pub const LEN: usize = 8 + 32 + 32 + 32 + 8 + 1 + 1;
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct FogReveal {
    pub fleet_departure_time: i64,
    pub fleet_owner: Pubkey,
    pub to_planet_id: u64,
}

// ─── Context Structs ──────────────────────────────────────────────────────────

#[derive(Accounts)]
#[instruction(round_id: u64)]
pub struct InitializeRound<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,

    #[account(
        init,
        payer = admin,
        space = RoundState::LEN,
        seeds = [b"round", round_id.to_le_bytes().as_ref()],
        bump
    )]
    pub round_state: Account<'info, RoundState>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(home_x: u64, home_y: u64)]
pub struct EnterRound<'info> {
    #[account(mut)]
    pub player: Signer<'info>,

    #[account(
        mut,
        seeds = [b"round", round_state.round_id.to_le_bytes().as_ref()],
        bump = round_state.bump
    )]
    pub round_state: Account<'info, RoundState>,

    #[account(
        init,
        payer = player,
        space = PlayerState::LEN,
        seeds = [b"player", round_state.round_id.to_le_bytes().as_ref(), player.key().as_ref()],
        bump
    )]
    pub player_state: Account<'info, PlayerState>,

    #[account(
        init,
        payer = player,
        space = PlanetState::LEN,
        seeds = [b"planet", round_state.round_id.to_le_bytes().as_ref(), planet_id_from_coords(home_x, home_y).to_le_bytes().as_ref()],
        bump
    )]
    pub home_planet: Account<'info, PlanetState>,

    /// CHECK: Treasury wallet for house fees
    #[account(mut, address = TREASURY.parse::<Pubkey>().unwrap())]
    pub treasury: AccountInfo<'info>,

    /// CHECK: Prize pool PDA — holds prize lamports
    #[account(
        mut,
        seeds = [b"prize_pool", round_state.round_id.to_le_bytes().as_ref()],
        bump
    )]
    pub prize_pool: AccountInfo<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(planet_x: u64, planet_y: u64)]
pub struct InitializePlanet<'info> {
    #[account(mut)]
    pub player: Signer<'info>,

    #[account(
        mut,
        seeds = [b"round", round_state.round_id.to_le_bytes().as_ref()],
        bump = round_state.bump
    )]
    pub round_state: Account<'info, RoundState>,

    #[account(
        mut,
        seeds = [b"player", round_state.round_id.to_le_bytes().as_ref(), player.key().as_ref()],
        bump = player_state.bump
    )]
    pub player_state: Account<'info, PlayerState>,

    #[account(
        init,
        payer = player,
        space = PlanetState::LEN,
        seeds = [b"planet", round_state.round_id.to_le_bytes().as_ref(), planet_id_from_coords(planet_x, planet_y).to_le_bytes().as_ref()],
        bump
    )]
    pub planet: Account<'info, PlanetState>,

    /// CHECK: Treasury wallet for move fees
    #[account(mut, address = TREASURY.parse::<Pubkey>().unwrap())]
    pub treasury: AccountInfo<'info>,

    pub system_program: Program<'info, System>,
}

/// ─── LaunchFleet context — Security hardened ─────────────────────────────────
///
/// Security changes vs original:
///   1. move_nonce — MoveNonce PDA (init_if_needed) enforces per-player per-round slot
///      monotonicity. Prevents same-slot replay / double-spend (Vulnerability 2).
///   2. move_record — Immutable MoveRecord PDA (init, no close) written at launch time.
///      Program-only authority. Player can NEVER close this. Game integrity is independent
///      of PermaData (Vulnerability 3).
///   3. treasury added so MoveRecord rent can be charged from player to treasury.
#[derive(Accounts)]
#[instruction(from_planet_id: u64, population_pct: u8, move_hash: [u8; 32], arrival_time: i64, encrypted_destination: [u8; 32], to_planet_id: u64)]
pub struct LaunchFleet<'info> {
    #[account(mut)]
    pub player: Signer<'info>,

    // Boxed to keep LaunchFleet::try_accounts stack frame within sBPF 4096-byte limit
    #[account(
        mut,
        seeds = [b"round", round_state.round_id.to_le_bytes().as_ref()],
        bump = round_state.bump
    )]
    pub round_state: Box<Account<'info, RoundState>>,

    #[account(
        mut,
        seeds = [b"player", round_state.round_id.to_le_bytes().as_ref(), player.key().as_ref()],
        bump = player_state.bump
    )]
    pub player_state: Box<Account<'info, PlayerState>>,

    #[account(
        mut,
        seeds = [b"planet", round_state.round_id.to_le_bytes().as_ref(), from_planet_id.to_le_bytes().as_ref()],
        bump = from_planet.bump
    )]
    pub from_planet: Box<Account<'info, PlanetState>>,
    // NOTE: to_planet is NOT included — destination is hidden until reveal

    /// Fleet PDA — created at launch, closed only by the program (treasury) after reveal/expiry.
    /// There is NO player-facing close instruction. Rent goes to treasury, not the player.
    #[account(
        init,
        payer = player,
        space = InFlightFleet::LEN,
        seeds = [b"fleet", round_state.round_id.to_le_bytes().as_ref(), player.key().as_ref(), Clock::get().unwrap().unix_timestamp.to_le_bytes().as_ref()],
        bump
    )]
    pub fleet: Box<Account<'info, InFlightFleet>>,

    /// MoveNonce PDA — must be initialized via `init_move_nonce` before first move.
    /// Loaded as mut here (no init) to reduce stack depth in try_accounts.
    /// Enforces slot monotonicity: each move must be in a strictly later slot.
    /// Seeds: [b"nonce", round_id, player]
    #[account(
        mut,
        seeds = [b"nonce", round_state.round_id.to_le_bytes().as_ref(), player.key().as_ref()],
        bump = move_nonce.bump
    )]
    pub move_nonce: Box<Account<'info, MoveNonce>>,

    /// MoveRecord PDA — immutable move registry entry. No close authority.
    /// Persists forever regardless of PermaData store lifetime.
    /// Seeds: [b"move_record", round_id, player, move_index]
    #[account(
        init,
        payer = player,
        space = MoveRecord::LEN,
        seeds = [
            b"move_record",
            round_state.round_id.to_le_bytes().as_ref(),
            player.key().as_ref(),
            player_state.moves_this_round.to_le_bytes().as_ref(),
        ],
        bump
    )]
    pub move_record: Box<Account<'info, MoveRecord>>,

    /// Optional: WormholePair PDA for instant travel between linked planets.
    /// When provided and valid, bypasses the range check and sets minimal arrival time.
    /// CHECK: Validated manually in the instruction body
    pub wormhole_pair: Option<Account<'info, WormholePair>>,

    /// CHECK: Treasury for move fees and MoveRecord rent
    #[account(mut, address = TREASURY.parse::<Pubkey>().unwrap())]
    pub treasury: AccountInfo<'info>,

    pub system_program: Program<'info, System>,
}

/// ─── ResolveArrival context — Security hardened ───────────────────────────────
///
/// Security change: fleet `close = treasury` (was `close = caller`).
/// Fleet rent goes to the program treasury — players have zero incentive to
/// trigger premature closes to reclaim rent (Vulnerability 1 fix).
#[derive(Accounts)]
#[instruction(fleet_id: u64, to_planet_id: u64)]
pub struct ResolveArrival<'info> {
    #[account(mut)]
    pub caller: Signer<'info>,

    #[account(
        mut,
        seeds = [b"round", round_state.round_id.to_le_bytes().as_ref()],
        bump = round_state.bump
    )]
    pub round_state: Account<'info, RoundState>,

    /// Fleet closed to treasury (not caller) — prevents rent-reclaim attack.
    #[account(
        mut,
        close = treasury,
        seeds = [b"fleet", fleet.round_id.to_le_bytes().as_ref(), fleet.owner.as_ref(), fleet.departure_time.to_le_bytes().as_ref()],
        bump = fleet.bump
    )]
    pub fleet: Account<'info, InFlightFleet>,

    #[account(
        mut,
        seeds = [b"planet", round_state.round_id.to_le_bytes().as_ref(), to_planet_id.to_le_bytes().as_ref()],
        bump = to_planet.bump
    )]
    pub to_planet: Account<'info, PlanetState>,

    /// CHECK: owner of fleet (to update player score)
    #[account(mut)]
    pub fleet_owner: AccountInfo<'info>,

    #[account(
        mut,
        seeds = [b"player", round_state.round_id.to_le_bytes().as_ref(), fleet.owner.as_ref()],
        bump = attacker_player.bump
    )]
    pub attacker_player: Account<'info, PlayerState>,

    /// CHECK: Treasury — receives fleet PDA rent on close (Vulnerability 1 fix)
    #[account(mut, address = TREASURY.parse::<Pubkey>().unwrap())]
    pub treasury: AccountInfo<'info>,

    pub system_program: Program<'info, System>,
}

/// ─── RevealMove context — Security hardened ───────────────────────────────────
///
/// Security change: fleet `close = treasury` (was `close = caller`).
/// Fleet rent goes to treasury on reveal — players cannot reclaim it (Vulnerability 1 fix).
/// PermaData store is accepted but NOT relied upon for game integrity (Vulnerability 3 fix).
/// Game integrity comes from MoveRecord PDA written at launch time.
#[derive(Accounts)]
#[instruction(fleet_id: u64, to_planet_id: u64, permadata_store_key: Pubkey)]
pub struct RevealMove<'info> {
    #[account(mut)]
    pub caller: Signer<'info>,

    #[account(
        mut,
        seeds = [b"round", round_state.round_id.to_le_bytes().as_ref()],
        bump = round_state.bump
    )]
    pub round_state: Account<'info, RoundState>,

    /// Fleet closed to treasury (not caller) — prevents rent-reclaim attack.
    #[account(
        mut,
        close = treasury,
        seeds = [b"fleet", fleet.round_id.to_le_bytes().as_ref(), fleet.owner.as_ref(), fleet.departure_time.to_le_bytes().as_ref()],
        bump = fleet.bump
    )]
    pub fleet: Account<'info, InFlightFleet>,

    #[account(
        mut,
        seeds = [b"planet", round_state.round_id.to_le_bytes().as_ref(), to_planet_id.to_le_bytes().as_ref()],
        bump = to_planet.bump
    )]
    pub to_planet: Account<'info, PlanetState>,

    /// CHECK: owner of fleet (to update player score)
    #[account(mut)]
    pub fleet_owner: AccountInfo<'info>,

    #[account(
        mut,
        seeds = [b"player", round_state.round_id.to_le_bytes().as_ref(), fleet.owner.as_ref()],
        bump = attacker_player.bump
    )]
    pub attacker_player: Account<'info, PlayerState>,

    /// CHECK: PermaData store — ADVISORY ONLY. Game integrity does NOT depend on this account.
    /// The MoveRecord PDA (written at launch_fleet time) is the source of truth.
    /// Even if a player closes their PermaData store, the MoveRecord persists immutably.
    /// This account is accepted for replay/history linkage but is not verified on-chain.
    /// Address verified off-chain / by client.
    /// CHECK: PermaData store is advisory — not required for game integrity
    pub permadata_store: AccountInfo<'info>,

    /// CHECK: Treasury — receives fleet PDA rent on close (Vulnerability 1 fix)
    #[account(mut, address = TREASURY.parse::<Pubkey>().unwrap())]
    pub treasury: AccountInfo<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(planet_id: u64, branch: u8)]
pub struct UpgradePlanet<'info> {
    #[account(mut)]
    pub player: Signer<'info>,

    #[account(
        mut,
        seeds = [b"round", round_state.round_id.to_le_bytes().as_ref()],
        bump = round_state.bump
    )]
    pub round_state: Account<'info, RoundState>,

    #[account(
        mut,
        seeds = [b"player", round_state.round_id.to_le_bytes().as_ref(), player.key().as_ref()],
        bump = player_state.bump
    )]
    pub player_state: Account<'info, PlayerState>,

    #[account(
        mut,
        seeds = [b"planet", round_state.round_id.to_le_bytes().as_ref(), planet_id.to_le_bytes().as_ref()],
        bump = planet.bump
    )]
    pub planet: Account<'info, PlanetState>,

    /// CHECK: Treasury for move fees
    #[account(mut, address = TREASURY.parse::<Pubkey>().unwrap())]
    pub treasury: AccountInfo<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct ToggleStealthMode<'info> {
    #[account(mut)]
    pub caller: Signer<'info>,

    #[account(
        mut,
        seeds = [b"round", round_state.round_id.to_le_bytes().as_ref()],
        bump = round_state.bump
    )]
    pub round_state: Account<'info, RoundState>,
}

#[derive(Accounts)]
pub struct TriggerFinalReveal<'info> {
    #[account(mut)]
    pub caller: Signer<'info>,

    #[account(
        mut,
        seeds = [b"round", round_state.round_id.to_le_bytes().as_ref()],
        bump = round_state.bump
    )]
    pub round_state: Account<'info, RoundState>,
}

#[derive(Accounts)]
pub struct FinalizeRound<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,

    #[account(
        mut,
        seeds = [b"round", round_state.round_id.to_le_bytes().as_ref()],
        bump = round_state.bump
    )]
    pub round_state: Account<'info, RoundState>,
}

#[derive(Accounts)]
#[instruction(rank: u8)]
pub struct ClaimPrize<'info> {
    #[account(mut)]
    pub player: Signer<'info>,

    #[account(
        seeds = [b"round", round_state.round_id.to_le_bytes().as_ref()],
        bump = round_state.bump
    )]
    pub round_state: Account<'info, RoundState>,

    #[account(
        mut,
        seeds = [b"player", round_state.round_id.to_le_bytes().as_ref(), player.key().as_ref()],
        bump = player_state.bump
    )]
    pub player_state: Account<'info, PlayerState>,

    /// CHECK: Prize pool PDA
    #[account(
        mut,
        seeds = [b"prize_pool", round_state.round_id.to_le_bytes().as_ref()],
        bump
    )]
    pub prize_pool: AccountInfo<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct RevealFogBatch<'info> {
    #[account(mut)]
    pub caller: Signer<'info>,

    #[account(
        mut,
        seeds = [b"round", round_state.round_id.to_le_bytes().as_ref()],
        bump = round_state.bump
    )]
    pub round_state: Account<'info, RoundState>,
    // remaining_accounts: groups of 3 per FogReveal — [fleet, to_planet, attacker_player]
}

#[derive(Accounts)]
pub struct ExpireGhostFleets<'info> {
    #[account(mut)]
    pub caller: Signer<'info>,

    #[account(
        mut,
        seeds = [b"round", round_state.round_id.to_le_bytes().as_ref()],
        bump = round_state.bump
    )]
    pub round_state: Account<'info, RoundState>,
    // remaining_accounts: pairs of 2 per fleet_key — [fleet, fleet.owner]
}

/// Initialize a player's MoveNonce PDA for replay protection.
/// Must be called once per player per round before their first launch_fleet.
/// Seeds: [b"nonce", round_id, player]
#[derive(Accounts)]
pub struct InitMoveNonce<'info> {
    #[account(mut)]
    pub player: Signer<'info>,

    #[account(
        seeds = [b"round", round_state.round_id.to_le_bytes().as_ref()],
        bump = round_state.bump
    )]
    pub round_state: Account<'info, RoundState>,

    #[account(
        init,
        payer = player,
        space = MoveNonce::LEN,
        seeds = [b"nonce", round_state.round_id.to_le_bytes().as_ref(), player.key().as_ref()],
        bump
    )]
    pub move_nonce: Account<'info, MoveNonce>,

    pub system_program: Program<'info, System>,
}

/// Read-only view for the replay engine. Accepts a single MoveRecord PDA and emits its data.
/// Client-side: enumerate PDAs via getProgramAccounts filtered by round_id + player, then
/// call this instruction per record to verify and surface move history.
#[derive(Accounts)]
#[instruction(round_id: u64, player: Pubkey, move_index: u32)]
pub struct GetPlayerMoveHistory<'info> {
    /// CHECK: any caller — read-only, no state changes
    pub caller: Signer<'info>,

    #[account(
        seeds = [
            b"move_record",
            round_id.to_le_bytes().as_ref(),
            player.as_ref(),
            move_index.to_le_bytes().as_ref(),
        ],
        bump = move_record.bump
    )]
    pub move_record: Account<'info, MoveRecord>,
}

// ─── Close Instructions — Admin-Only Rent Reclamation ────────────────────────
///
/// These instructions let the round admin close program-owned PDAs after the
/// round is finalized, reclaiming rent back to the admin wallet.
/// Each instruction verifies admin authority and that the round is finalized.
/// The `close = admin` Anchor attribute handles the actual rent transfer.

/// Admin closes a player state PDA after round finalization, reclaiming rent.
#[derive(Accounts)]
#[instruction(round_id: u64)]
pub struct ClosePlayerState<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,

    #[account(
        mut,
        close = admin,
    )]
    pub player_state: Account<'info, PlayerState>,

    #[account(
        seeds = [b"round", round_id.to_le_bytes().as_ref()],
        bump = round_state.bump
    )]
    pub round_state: Account<'info, RoundState>,

    pub system_program: Program<'info, System>,
}

/// Admin closes a planet PDA after round finalization, reclaiming rent.
#[derive(Accounts)]
#[instruction(round_id: u64, planet_id: u64)]
pub struct ClosePlanet<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,

    #[account(
        mut,
        close = admin,
    )]
    pub planet: Account<'info, PlanetState>,

    #[account(
        seeds = [b"round", round_id.to_le_bytes().as_ref()],
        bump = round_state.bump
    )]
    pub round_state: Account<'info, RoundState>,

    pub system_program: Program<'info, System>,
}

/// Admin closes the round state PDA after finalization, reclaiming rent.
/// Round must be finalized. Admin verified via `has_one` constraint.
#[derive(Accounts)]
#[instruction(round_id: u64)]
pub struct CloseRound<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,

    #[account(
        mut,
        close = admin,
        has_one = admin @ DFError::Unauthorized,
        seeds = [b"round", round_id.to_le_bytes().as_ref()],
        bump = round_state.bump
    )]
    pub round_state: Account<'info, RoundState>,

    pub system_program: Program<'info, System>,
}

/// Admin closes an expired/resolved fleet PDA after round finalization, reclaiming rent.
#[derive(Accounts)]
#[instruction(round_id: u64, fleet_id: u64)]
pub struct CloseFleet<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,

    #[account(
        mut,
        close = admin,
    )]
    pub fleet: Account<'info, InFlightFleet>,

    #[account(
        seeds = [b"round", round_id.to_le_bytes().as_ref()],
        bump = round_state.bump
    )]
    pub round_state: Account<'info, RoundState>,

    pub system_program: Program<'info, System>,
}

// ─── Prospecting Context ─────────────────────────────────────────────────────

#[derive(Accounts)]
pub struct ProspectPlanet<'info> {
    #[account(mut)]
    pub player: Signer<'info>,

    #[account(
        mut,
        seeds = [b"round", round_state.round_id.to_le_bytes().as_ref()],
        bump = round_state.bump
    )]
    pub round_state: Account<'info, RoundState>,

    #[account(
        mut,
        seeds = [b"player", round_state.round_id.to_le_bytes().as_ref(), player.key().as_ref()],
        bump = player_state.bump
    )]
    pub player_state: Account<'info, PlayerState>,

    #[account(
        mut,
        seeds = [b"planet", round_state.round_id.to_le_bytes().as_ref(), planet.planet_id.to_le_bytes().as_ref()],
        bump = planet.bump
    )]
    pub planet: Account<'info, PlanetState>,

    /// CHECK: Treasury for fees
    #[account(mut, address = TREASURY.parse::<Pubkey>().unwrap())]
    pub treasury: AccountInfo<'info>,

    pub system_program: Program<'info, System>,
}

// ─── Boost Context ────────────────────────────────────────────────────────────

#[derive(Accounts)]
pub struct ApplyBoost<'info> {
    #[account(mut)]
    pub player: Signer<'info>,

    #[account(
        mut,
        seeds = [b"round", round_state.round_id.to_le_bytes().as_ref()],
        bump = round_state.bump
    )]
    pub round_state: Account<'info, RoundState>,

    #[account(
        mut,
        seeds = [b"player", round_state.round_id.to_le_bytes().as_ref(), player.key().as_ref()],
        bump = player_state.bump
    )]
    pub player_state: Account<'info, PlayerState>,

    #[account(
        mut,
        seeds = [b"planet", round_state.round_id.to_le_bytes().as_ref(), planet.planet_id.to_le_bytes().as_ref()],
        bump = planet.bump
    )]
    pub planet: Account<'info, PlanetState>,

    /// CHECK: Treasury for fees
    #[account(mut, address = TREASURY.parse::<Pubkey>().unwrap())]
    pub treasury: AccountInfo<'info>,

    pub system_program: Program<'info, System>,
}

// ─── Artifact Context ─────────────────────────────────────────────────────────

#[derive(Accounts)]
pub struct DiscoverArtifact<'info> {
    #[account(mut)]
    pub player: Signer<'info>,

    #[account(
        mut,
        seeds = [b"round", round_state.round_id.to_le_bytes().as_ref()],
        bump = round_state.bump
    )]
    pub round_state: Account<'info, RoundState>,

    #[account(
        mut,
        seeds = [b"player", round_state.round_id.to_le_bytes().as_ref(), player.key().as_ref()],
        bump = player_state.bump
    )]
    pub player_state: Account<'info, PlayerState>,

    #[account(
        mut,
        seeds = [b"planet", round_state.round_id.to_le_bytes().as_ref(), planet.planet_id.to_le_bytes().as_ref()],
        bump = planet.bump
    )]
    pub planet: Account<'info, PlanetState>,

    /// CHECK: Treasury for fees
    #[account(mut, address = TREASURY.parse::<Pubkey>().unwrap())]
    pub treasury: AccountInfo<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct EquipArtifact<'info> {
    #[account(mut)]
    pub player: Signer<'info>,

    #[account(
        mut,
        seeds = [b"planet", round_state.round_id.to_le_bytes().as_ref(), planet.planet_id.to_le_bytes().as_ref()],
        bump = planet.bump
    )]
    pub planet: Account<'info, PlanetState>,

    #[account(
        seeds = [b"round", round_state.round_id.to_le_bytes().as_ref()],
        bump = round_state.bump
    )]
    pub round_state: Account<'info, RoundState>,
}

#[derive(Accounts)]
pub struct UnequipArtifact<'info> {
    #[account(mut)]
    pub player: Signer<'info>,

    #[account(
        mut,
        seeds = [b"planet", round_state.round_id.to_le_bytes().as_ref(), planet.planet_id.to_le_bytes().as_ref()],
        bump = planet.bump
    )]
    pub planet: Account<'info, PlanetState>,

    #[account(
        seeds = [b"round", round_state.round_id.to_le_bytes().as_ref()],
        bump = round_state.bump
    )]
    pub round_state: Account<'info, RoundState>,
}

// ─── Wormhole Context ─────────────────────────────────────────────────────────

#[derive(Accounts)]
#[instruction(planet_a_id: u64, planet_b_id: u64, sorted_a: Pubkey, sorted_b: Pubkey)]
pub struct CreateWormhole<'info> {
    #[account(mut)]
    pub player: Signer<'info>,

    #[account(
        mut,
        seeds = [b"round", round_state.round_id.to_le_bytes().as_ref()],
        bump = round_state.bump
    )]
    pub round_state: Box<Account<'info, RoundState>>,

    #[account(
        mut,
        seeds = [b"player", round_state.round_id.to_le_bytes().as_ref(), player.key().as_ref()],
        bump = player_state.bump
    )]
    pub player_state: Box<Account<'info, PlayerState>>,

    #[account(
        seeds = [b"planet", round_state.round_id.to_le_bytes().as_ref(), planet_a_id.to_le_bytes().as_ref()],
        bump = planet_a.bump
    )]
    pub planet_a: Box<Account<'info, PlanetState>>,

    #[account(
        seeds = [b"planet", round_state.round_id.to_le_bytes().as_ref(), planet_b_id.to_le_bytes().as_ref()],
        bump = planet_b.bump
    )]
    pub planet_b: Box<Account<'info, PlanetState>>,

    #[account(
        init,
        payer = player,
        space = WormholePair::LEN,
        seeds = [
            b"wormhole",
            round_state.round_id.to_le_bytes().as_ref(),
            sorted_a.as_ref(),
            sorted_b.as_ref(),
        ],
        bump
    )]
    pub wormhole_pair: Box<Account<'info, WormholePair>>,

    /// CHECK: Treasury for fees
    #[account(mut, address = TREASURY.parse::<Pubkey>().unwrap())]
    pub treasury: AccountInfo<'info>,

    pub system_program: Program<'info, System>,
}

// ─── Hat Cosmetics Context ────────────────────────────────────────────────────

#[derive(Accounts)]
pub struct SetHat<'info> {
    #[account(mut)]
    pub player: Signer<'info>,

    #[account(
        mut,
        seeds = [b"planet", round_state.round_id.to_le_bytes().as_ref(), planet.planet_id.to_le_bytes().as_ref()],
        bump = planet.bump
    )]
    pub planet: Account<'info, PlanetState>,

    #[account(
        seeds = [b"round", round_state.round_id.to_le_bytes().as_ref()],
        bump = round_state.bump
    )]
    pub round_state: Account<'info, RoundState>,
}

// ─── Program ──────────────────────────────────────────────────────────────────

#[program]
pub mod darkforest_x1 {
    use super::*;

    /// Initialize a player's MoveNonce PDA — call once per round before first launch_fleet.
    /// This separates the nonce init from launch_fleet to keep the stack frame within sBPF limits.
    pub fn init_move_nonce(ctx: Context<InitMoveNonce>) -> Result<()> {
        let nonce = &mut ctx.accounts.move_nonce;
        nonce.round_id = ctx.accounts.round_state.round_id;
        nonce.player = ctx.accounts.player.key();
        nonce.last_move_slot = 0; // will be updated on first launch_fleet
        nonce.bump = ctx.bumps.move_nonce;
        msg!("MoveNonce initialized for player {} round {}",
            ctx.accounts.player.key(), ctx.accounts.round_state.round_id);
        Ok(())
    }

    /// Admin creates a new round
    pub fn initialize_round(
        ctx: Context<InitializeRound>,
        round_id: u64,
        game_pubkey: [u8; 32],
    ) -> Result<()> {
        let round = &mut ctx.accounts.round_state;
        let clock = Clock::get()?;

        round.round_id = round_id;
        round.admin = ctx.accounts.admin.key();
        round.start_time = clock.unix_timestamp;
        round.end_time = clock.unix_timestamp + ROUND_DURATION_SECONDS;
        round.total_entries = 0;
        round.prize_pool = 0;
        round.house_collected = 0;
        round.move_fees_collected = 0;
        round.is_active = true;
        round.is_finalized = false;
        round.stealth_mode_active = false;
        round.final_stealth_triggered = false;
        round.entry_deadline = clock.unix_timestamp + ENTRY_WINDOW_SECONDS;
        // Fog ends when the final stealth period ends (day 29) — after that anyone may force reveals
        round.fog_end_time = clock.unix_timestamp + 29 * 86400;
        round.game_pubkey = game_pubkey;
        round.bump = ctx.bumps.round_state;

        msg!("Round {} initialized. Ends: {}", round_id, round.end_time);
        Ok(())
    }

    /// Player pays entry fee, claims home planet
    pub fn enter_round(ctx: Context<EnterRound>, home_x: u64, home_y: u64) -> Result<()> {
        require!(ctx.accounts.round_state.is_active, DFError::RoundNotActive);
        require!(home_x < UNIVERSE_SIZE, DFError::OutOfBounds);
        require!(home_y < UNIVERSE_SIZE, DFError::OutOfBounds);

        // Entry window: only allowed in the first 7 days of the round
        let now = Clock::get()?.unix_timestamp;
        require!(
            now <= ctx.accounts.round_state.entry_deadline,
            DFError::EntryWindowClosed
        );

        let round_id = ctx.accounts.round_state.round_id;
        let planet_id = planet_id_from_coords(home_x, home_y);

        // Split entry fee: 60% house, 40% prize pool
        let house_fee = ENTRY_FEE_LAMPORTS * HOUSE_PCT / 100;
        let prize_fee = ENTRY_FEE_LAMPORTS * PRIZE_PCT / 100;

        // Transfer to treasury
        system_program::transfer(
            CpiContext::new(
                ctx.accounts.system_program.to_account_info(),
                system_program::Transfer {
                    from: ctx.accounts.player.to_account_info(),
                    to: ctx.accounts.treasury.to_account_info(),
                },
            ),
            house_fee,
        )?;

        // Transfer to prize pool PDA
        system_program::transfer(
            CpiContext::new(
                ctx.accounts.system_program.to_account_info(),
                system_program::Transfer {
                    from: ctx.accounts.player.to_account_info(),
                    to: ctx.accounts.prize_pool.to_account_info(),
                },
            ),
            prize_fee,
        )?;

        // Update round
        let round = &mut ctx.accounts.round_state;
        round.total_entries += 1;
        round.prize_pool += prize_fee;
        round.house_collected += house_fee;

        // Init player state
        let player = &mut ctx.accounts.player_state;
        player.wallet = ctx.accounts.player.key();
        player.round_id = round_id;
        player.home_planet_id = planet_id;
        player.score = 0;
        player.moves_this_round = 0;
        player.silver = INITIAL_SILVER;
        player.has_claimed = false;
        player.bump = ctx.bumps.player_state;

        // Init home planet
        let clock = Clock::get()?;
        let home = &mut ctx.accounts.home_planet;
        home.planet_id = planet_id;
        home.owner = ctx.accounts.player.key();
        home.level = 0;
        home.population = BASE_POPULATION_CAP / 2;
        home.population_cap = BASE_POPULATION_CAP * 5; // home planets start stronger
        home.silver = BASE_SILVER;
        home.silver_capacity = BASE_SILVER + PROSPECT_SILVER_CAPACITY_INCREASE; // home starts with 1 free prospect
        home.silver_per_sec = 0;
        home.defense = BASE_DEFENSE;
        home.last_updated = clock.unix_timestamp;
        home.last_prospect_time = 0;
        home.is_home = true;
        home.round_id = round_id;
        home.coord_x = home_x;
        home.coord_y = home_y;
        home.prospect_count = 0;
        home.active_boosts = [Boost::default(); 4];
        home.num_active_boosts = 0;
        home.artifact = None;
        let planet_type = roll_planet_type(planet_id.wrapping_add(clock.slot));
        home.range = default_range_for_type(&planet_type);
        home.planet_type = planet_type;
        home.upgrade_levels = [0u8; 4];
        home.hat = String::new();
        home.bump = ctx.bumps.home_planet;

        msg!("Player {} entered round {}. Home planet: {} at ({},{})", 
            ctx.accounts.player.key(), round_id, planet_id, home_x, home_y);
        Ok(())
    }

    /// Player discovers and claims an unowned planet
    pub fn initialize_planet(ctx: Context<InitializePlanet>, planet_x: u64, planet_y: u64) -> Result<()> {
        let round = &ctx.accounts.round_state;
        require!(round.is_active, DFError::RoundNotActive);
        require!(planet_x < UNIVERSE_SIZE, DFError::OutOfBounds);
        require!(planet_y < UNIVERSE_SIZE, DFError::OutOfBounds);

        let planet_id = planet_id_from_coords(planet_x, planet_y);
        let move_fee = calculate_move_fee(ctx.accounts.player_state.moves_this_round);

        // Charge move fee
        system_program::transfer(
            CpiContext::new(
                ctx.accounts.system_program.to_account_info(),
                system_program::Transfer {
                    from: ctx.accounts.player.to_account_info(),
                    to: ctx.accounts.treasury.to_account_info(),
                },
            ),
            move_fee,
        )?;

        // Update round fee tracking
        let round_id = round.round_id;
        ctx.accounts.round_state.move_fees_collected += move_fee;

        // Update player
        let player = &mut ctx.accounts.player_state;
        player.moves_this_round += 1;

        // Init planet
        let clock = Clock::get()?;
        let planet = &mut ctx.accounts.planet;
        planet.planet_id = planet_id;
        planet.owner = ctx.accounts.player.key();
        planet.level = 0;
        planet.population = BASE_POPULATION_CAP / 2;
        planet.population_cap = BASE_POPULATION_CAP;
        planet.silver = BASE_SILVER;
        planet.silver_capacity = BASE_SILVER;
        planet.silver_per_sec = 0;
        planet.defense = BASE_DEFENSE;
        planet.last_updated = clock.unix_timestamp;
        planet.last_prospect_time = 0;
        planet.is_home = false;
        planet.round_id = round_id;
        planet.coord_x = planet_x;
        planet.coord_y = planet_y;
        planet.prospect_count = 0;
        planet.active_boosts = [Boost::default(); 4];
        planet.num_active_boosts = 0;
        planet.artifact = None;
        let planet_type = roll_planet_type(planet_id.wrapping_add(clock.slot));
        planet.range = default_range_for_type(&planet_type);
        planet.planet_type = planet_type;
        planet.upgrade_levels = [0u8; 4];
        planet.hat = String::new();
        planet.bump = ctx.bumps.planet;

        msg!("Planet {} claimed at ({},{}) by {}", planet_id, planet_x, planet_y, ctx.accounts.player.key());
        Ok(())
    }

    /// Launch a fleet from one planet toward a hidden destination.
    ///
    /// Security guarantees (hardened):
    ///
    ///   1. RENT RECLAIM PROTECTION (Vulnerability 1):
    ///      Fleet PDA rent goes to treasury on close (resolve/reveal/expire), never back to the player.
    ///      No player-facing instruction can close the fleet PDA directly.
    ///
    ///   2. REPLAY / DOUBLE-SPEND PROTECTION (Vulnerability 2):
    ///      MoveNonce PDA enforces slot monotonicity. Current slot must be strictly greater than
    ///      the player's last accepted move slot. Same-slot submits are rejected on-chain.
    ///
    ///   3. MOVE REGISTRY — GHOST ERASE PROTECTION (Vulnerability 3 / Task 2):
    ///      MoveRecord PDA is written at launch time. Close authority: NONE. This account is
    ///      permanent. Even if the player closes their PermaData store, this record persists.
    ///      Game integrity (hash commitment) lives here, NOT in PermaData.
    ///      PermaData is advisory replay history only.
    ///
    /// move_hash = SHA256(to_planet_id.le_bytes || departure_time.le_bytes || owner.bytes)
    pub fn launch_fleet(
        ctx: Context<LaunchFleet>,
        from_planet_id: u64,
        population_pct: u8,
        move_hash: [u8; 32],
        arrival_time: i64,
        encrypted_destination: [u8; 32],
        to_planet_id: u64,
    ) -> Result<()> {
        require!(population_pct > 0 && population_pct <= 100, DFError::InvalidPopulationPct);

        let round_id = ctx.accounts.round_state.round_id;
        let round_is_active = ctx.accounts.round_state.is_active;
        let round_end_time = ctx.accounts.round_state.end_time;
        require!(round_is_active, DFError::RoundNotActive);

        let clock = Clock::get()?;
        let current_slot = clock.slot;
        let now = clock.unix_timestamp;

        // ── Lock period check ──────────────────────────────────────────────
        require!(
            now <= round_end_time - LOCK_PERIOD_SECONDS,
            DFError::RoundLocked
        );

        // ── Ownership check ────────────────────────────────────────────────
        require!(
            ctx.accounts.from_planet.owner == ctx.accounts.player.key(),
            DFError::Unauthorized
        );

        // ── Wormhole / Range Check ─────────────────────────────────────────
        // If a valid wormhole pair connects source and destination, bypass range + set minimal arrival.
        // Otherwise, validate arrival time normally.
        let effective_arrival_time = if let Some(ref wormhole_pair) = ctx.accounts.wormhole_pair {
            // Verify wormhole connects from_planet to to_planet
            let from_planet_key = ctx.accounts.from_planet.key();
            let (to_planet_pda, _) = Pubkey::find_program_address(
                &[
                    b"planet",
                    &round_id.to_le_bytes(),
                    &to_planet_id.to_le_bytes(),
                ],
                ctx.program_id,
            );
            require!(
                (wormhole_pair.planet_a == from_planet_key && wormhole_pair.planet_b == to_planet_pda)
                    || (wormhole_pair.planet_a == to_planet_pda && wormhole_pair.planet_b == from_planet_key),
                DFError::Unauthorized
            );
            require!(wormhole_pair.active, DFError::Unauthorized);
            // Wormhole travel: range bypassed, arrival is immediate
            msg!("Wormhole travel: planet {} -> {}, range bypassed", from_planet_id, to_planet_id);
            now.saturating_add(1)
        } else {
            // ── Arrival time validation ────────────────────────────────────
            require!(arrival_time > now, DFError::ArrivalTimeInvalid);
            require!(
                arrival_time <= now + MAX_ARRIVAL_WINDOW_SECONDS,
                DFError::ArrivalTimeInvalid
            );
            arrival_time
        };

        // ── Vulnerability 2: Replay / Double-spend Protection ──────────────
        // MoveNonce PDA must be initialized via init_move_nonce before first move.
        // Each move must be in a strictly later slot than the previous one.
        // On first move after init, last_move_slot = 0, so any slot > 0 passes.
        let nonce = &mut ctx.accounts.move_nonce;
        require!(
            current_slot > nonce.last_move_slot,
            DFError::MoveReplayDetected
        );
        nonce.last_move_slot = current_slot;

        // ── Population calculation ─────────────────────────────────────────
        let pop_to_send = ctx.accounts.from_planet.population * population_pct as u64 / 100;
        require!(pop_to_send > 0, DFError::InsufficientPopulation);

        // ── Stealth mode: require non-zero hash ────────────────────────────
        let stealth_active = ctx.accounts.round_state.stealth_mode_active;
        if stealth_active {
            let zero_hash = [0u8; 32];
            require!(move_hash != zero_hash, DFError::MoveHashRequired);
        }

        // ── Move fee (tiered + stealth multiplier) ─────────────────────────
        let move_index = ctx.accounts.player_state.moves_this_round;
        let base_fee = calculate_move_fee(move_index);
        let move_fee = if stealth_active {
            base_fee * STEALTH_MOVE_MULTIPLIER / 10
        } else {
            base_fee
        };
        // Additional rent for the immutable MoveRecord PDA
        let total_fee = move_fee + MOVE_RECORD_RENT_LAMPORTS;

        system_program::transfer(
            CpiContext::new(
                ctx.accounts.system_program.to_account_info(),
                system_program::Transfer {
                    from: ctx.accounts.player.to_account_info(),
                    to: ctx.accounts.treasury.to_account_info(),
                },
            ),
            total_fee,
        )?;

        // ── State updates ──────────────────────────────────────────────────
        ctx.accounts.from_planet.population -= pop_to_send;
        ctx.accounts.round_state.move_fees_collected += total_fee;

        let player = &mut ctx.accounts.player_state;
        player.moves_this_round += 1;

        // ── Create InFlightFleet ───────────────────────────────────────────
        let fleet = &mut ctx.accounts.fleet;
        fleet.fleet_id = now as u64;
        fleet.owner = ctx.accounts.player.key();
        fleet.from_planet = from_planet_id;
        fleet.population = pop_to_send;
        fleet.departure_time = now;
        fleet.arrival_time = effective_arrival_time;
        fleet.round_id = round_id;
        fleet.move_hash = move_hash;
        fleet.is_revealed = false;
        fleet.is_expired = false;
        fleet.revealed_to_planet_id = 0;
        fleet.encrypted_destination = encrypted_destination;
        fleet.bump = ctx.bumps.fleet;

        // ── Create MoveRecord — immutable, no close authority ──────────────
        // This is the game's source of truth for move history. PermaData is advisory only.
        let record = &mut ctx.accounts.move_record;
        record.round_id = round_id;
        record.player = ctx.accounts.player.key();
        record.move_index = move_index;
        record.move_hash = move_hash;
        record.from_planet_id = from_planet_id;
        record.population_sent = pop_to_send;
        record.departure_time = now;
        record.is_fog_move = stealth_active;
        // perma_store_key defaults to SystemProgram — updated off-chain if PermaData used
        record.perma_store_key = anchor_lang::system_program::ID;
        record.slot = current_slot;
        record.bump = ctx.bumps.move_record;

        emit!(MoveRecordCreated {
            round_id,
            player: ctx.accounts.player.key(),
            move_index,
            move_hash,
            from_planet_id,
            population_sent: pop_to_send,
            departure_time: now,
            is_fog_move: stealth_active,
            slot: current_slot,
        });

        msg!(
            "Fleet launched: {} pop from planet {}, hidden dest, arrives {}",
            pop_to_send, from_planet_id, arrival_time
        );
        msg!(
            "Stealth: {}. Move fee: {} lamports. MoveRecord #{} written at slot {}.",
            stealth_active, total_fee, move_index, current_slot
        );
        Ok(())
    }

    /// Anyone can call this to sync the on-chain stealth flag with the current time
    pub fn toggle_stealth_mode(ctx: Context<ToggleStealthMode>) -> Result<()> {
        let round = &mut ctx.accounts.round_state;
        require!(round.is_active, DFError::RoundNotActive);

        let clock = Clock::get()?;
        let now = clock.unix_timestamp;
        let was_dark = round.stealth_mode_active;
        let is_dark = is_stealth_mode(round.start_time, now);

        round.stealth_mode_active = is_dark;

        emit!(StealthModeChanged {
            round_id: round.round_id,
            is_dark,
            timestamp: now,
        });

        if was_dark != is_dark {
            if is_dark {
                msg!("Round {} entered DARK (stealth) period at {}", round.round_id, now);
            } else {
                msg!("Round {} returned to LIGHT period at {}", round.round_id, now);
            }
        } else {
            msg!("Round {} stealth mode unchanged: dark={}", round.round_id, is_dark);
        }

        Ok(())
    }

    /// Trigger the Final Reveal — can only be called after day 29
    pub fn trigger_final_reveal(ctx: Context<TriggerFinalReveal>) -> Result<()> {
        let round = &mut ctx.accounts.round_state;
        require!(round.is_active, DFError::RoundNotActive);
        require!(!round.final_stealth_triggered, DFError::FinalRevealAlreadyTriggered);

        let clock = Clock::get()?;
        let elapsed = clock.unix_timestamp - round.start_time;
        require!(elapsed >= 29 * 86400, DFError::TooEarlyForReveal);

        round.final_stealth_triggered = true;
        round.is_active = false;
        round.stealth_mode_active = false;

        let total_players = round.total_entries;

        emit!(FinalReveal {
            round_id: round.round_id,
            timestamp: clock.unix_timestamp,
            total_players,
        });

        msg!("Round {} FINAL REVEAL triggered at {}. {} players. All unrevealed fleets destroyed.",
            round.round_id, clock.unix_timestamp, total_players);
        msg!("Call finalize_round to calculate scores and open prize claims.");
        Ok(())
    }

    /// Resolve a fleet arrival (legacy — use reveal_move for fog-of-war fleets)
    pub fn resolve_arrival(ctx: Context<ResolveArrival>, _fleet_id: u64, _to_planet_id: u64) -> Result<()> {
        let clock = Clock::get()?;
        require!(
            clock.unix_timestamp >= ctx.accounts.fleet.arrival_time,
            DFError::FleetNotArrived
        );

        let fleet_owner = ctx.accounts.fleet.owner;
        let attacker_pop = ctx.accounts.fleet.population;
        let target_planet = &mut ctx.accounts.to_planet;
        let attacker_player = &mut ctx.accounts.attacker_player;

        if target_planet.owner == fleet_owner {
            target_planet.population = (target_planet.population + attacker_pop)
                .min(target_planet.population_cap);
            msg!("Reinforced planet {} with {} pop", target_planet.planet_id, attacker_pop);
        } else {
            let defense_factor = target_planet.defense;
            let effective_defense = target_planet.population
                .saturating_mul(defense_factor)
                .saturating_div(100);

            if attacker_pop > effective_defense {
                let remaining_attackers = attacker_pop - effective_defense;
                target_planet.owner = fleet_owner;
                target_planet.population = remaining_attackers.min(target_planet.population_cap);
                target_planet.last_updated = clock.unix_timestamp;

                attacker_player.score = attacker_player.score
                    .saturating_add(target_planet.level as u64 + 1);

                msg!("Planet {} captured! Attacker wins with {} remaining pop", 
                    target_planet.planet_id, remaining_attackers);
            } else {
                let remaining_defenders = effective_defense - attacker_pop;
                target_planet.population = (remaining_defenders * 100 / defense_factor)
                    .min(target_planet.population_cap);
                target_planet.last_updated = clock.unix_timestamp;

                msg!("Planet {} defended! Defender wins with {} remaining pop", 
                    target_planet.planet_id, target_planet.population);
            }
        }

        // Fleet account closed to treasury by Anchor (close = treasury)
        Ok(())
    }

    /// Reveal the destination of a hidden fleet and resolve combat.
    ///
    /// Security: fleet rent goes to treasury (not caller). PermaData is advisory only —
    /// game integrity comes from the MoveRecord PDA written at launch_fleet time.
    pub fn reveal_move(
        ctx: Context<RevealMove>,
        _fleet_id: u64,
        to_planet_id: u64,
        permadata_store_key: Pubkey,
    ) -> Result<()> {
        let clock = Clock::get()?;

        require!(
            clock.unix_timestamp >= ctx.accounts.fleet.arrival_time,
            DFError::FleetNotArrived
        );
        require!(!ctx.accounts.fleet.is_revealed, DFError::FleetAlreadyRevealed);

        // Verify the reveal commitment:
        // move_hash = SHA256(to_planet_id || departure_time || owner)
        let expected_hash = anchor_lang::solana_program::hash::hashv(&[
            &to_planet_id.to_le_bytes(),
            &ctx.accounts.fleet.departure_time.to_le_bytes(),
            ctx.accounts.fleet.owner.as_ref(),
        ]);
        require!(
            expected_hash.to_bytes() == ctx.accounts.fleet.move_hash,
            DFError::InvalidReveal
        );

        let fleet_owner = ctx.accounts.fleet.owner;
        let attacker_pop = ctx.accounts.fleet.population;
        let target_planet = &mut ctx.accounts.to_planet;
        let attacker_player = &mut ctx.accounts.attacker_player;

        if target_planet.owner == fleet_owner {
            target_planet.population = (target_planet.population + attacker_pop)
                .min(target_planet.population_cap);
            msg!("Reinforced planet {} with {} pop", target_planet.planet_id, attacker_pop);
        } else {
            let defense_factor = target_planet.defense;
            let effective_defense = target_planet.population
                .saturating_mul(defense_factor)
                .saturating_div(100);

            if attacker_pop > effective_defense {
                let remaining_attackers = attacker_pop - effective_defense;
                target_planet.owner = fleet_owner;
                target_planet.population = remaining_attackers.min(target_planet.population_cap);
                target_planet.last_updated = clock.unix_timestamp;

                attacker_player.score = attacker_player.score
                    .saturating_add(target_planet.level as u64 + 1);

                msg!("Planet {} captured via reveal! {} remaining pop",
                    target_planet.planet_id, remaining_attackers);
            } else {
                let remaining_defenders = effective_defense - attacker_pop;
                target_planet.population = (remaining_defenders * 100 / defense_factor)
                    .min(target_planet.population_cap);
                target_planet.last_updated = clock.unix_timestamp;

                msg!("Planet {} defended via reveal! {} remaining pop",
                    target_planet.planet_id, target_planet.population);
            }
        }

        // Note: permadata_store_key accepted for replay linkage but NOT used for game integrity.
        // The MoveRecord PDA written at launch_fleet is the authoritative record.
        msg!("PermaData advisory key: {}", permadata_store_key);

        // Fleet account closed to treasury by Anchor (close = treasury)
        ctx.accounts.fleet.is_revealed = true;
        Ok(())
    }

    /// Upgrade a planet using silver
    pub fn upgrade_planet(ctx: Context<UpgradePlanet>, _planet_id: u64, branch: u8) -> Result<()> {
        let round = &ctx.accounts.round_state;
        require!(round.is_active, DFError::RoundNotActive);
        require!(branch < UPGRADE_BRANCHES, DFError::InvalidBranch);

        require!(
            ctx.accounts.planet.owner == ctx.accounts.player.key(),
            DFError::Unauthorized
        );

        let current_level = ctx.accounts.planet.upgrade_levels[branch as usize];
        require!(current_level < UPGRADE_LEVELS, DFError::MaxUpgradeLevel);

        // Cost curves per branch per level (index = next level, but we charge for the level being upgraded TO)
        // Level 0->1 costs index 0, 1->2 costs index 1, 2->3 costs index 2
        // current_level is 0-2 when eligible, so the cost index IS current_level (since we're going to current_level+1 which was index current_level)
        let silver_cost: u64 = match branch {
            0 => { // Defense: [100, 500, 2500, 10000]
                [100u64, 500, 2500, 10000][current_level as usize]
            }
            1 => { // Range: [200, 1000, 5000, 20000]
                [200u64, 1000, 5000, 20000][current_level as usize]
            }
            2 => { // Speed: [150, 750, 3750, 15000]
                [150u64, 750, 3750, 15000][current_level as usize]
            }
            3 => { // Trade: [300, 1500, 7500, 30000]
                [300u64, 1500, 7500, 30000][current_level as usize]
            }
            _ => return Err(DFError::InvalidBranch.into()),
        };

        let clock = Clock::get()?;
        let now = clock.unix_timestamp;
        let current_silver = calculate_current_silver(&ctx.accounts.planet, now);
        require!(current_silver >= silver_cost, DFError::InsufficientSilver);

        let move_fee = calculate_move_fee(ctx.accounts.player_state.moves_this_round);

        system_program::transfer(
            CpiContext::new(
                ctx.accounts.system_program.to_account_info(),
                system_program::Transfer {
                    from: ctx.accounts.player.to_account_info(),
                    to: ctx.accounts.treasury.to_account_info(),
                },
            ),
            move_fee,
        )?;

        ctx.accounts.round_state.move_fees_collected =
            ctx.accounts.round_state.move_fees_collected.checked_add(move_fee).unwrap();
        ctx.accounts.player_state.moves_this_round =
            ctx.accounts.player_state.moves_this_round.checked_add(1).unwrap();

        let planet = &mut ctx.accounts.planet;
        planet.silver = current_silver.checked_sub(silver_cost).unwrap();
        planet.last_updated = now;

        // Increase the branch level
        planet.upgrade_levels[branch as usize] = planet.upgrade_levels[branch as usize]
            .checked_add(1)
            .unwrap();

        // Apply stat bonuses based on branch and new level
        let new_level = planet.upgrade_levels[branch as usize];
        match branch {
            0 => { // Defense: +25 defense per level
                planet.defense = planet.defense.saturating_add(25);
                msg!("Planet {} defense upgraded to branch level {}, defense {}",
                    planet.planet_id, new_level, planet.defense);
            }
            1 => { // Range: +10000 range per level
                planet.range = planet.range.saturating_add(10_000);
                msg!("Planet {} range upgraded to branch level {}, range {}",
                    planet.planet_id, new_level, planet.range);
            }
            2 => { // Speed: +25 speed per level
                msg!("Planet {} speed upgraded to branch level {}",
                    planet.planet_id, new_level);
            }
            3 => { // Trade: +10% silver capacity per level
                let bonus = planet.silver_capacity.saturating_div(10);
                planet.silver_capacity = planet.silver_capacity.saturating_add(bonus);
                msg!("Planet {} trade upgraded to branch level {}, silver_capacity {}",
                    planet.planet_id, new_level, planet.silver_capacity);
            }
            _ => {}
        }

        emit!(PlanetUpgraded {
            planet_id: planet.planet_id,
            owner: ctx.accounts.player.key(),
            branch,
            new_level,
            silver_cost,
            timestamp: now,
        });

        Ok(())
    }

    /// Admin finalizes the round after final reveal has been triggered
    pub fn finalize_round(ctx: Context<FinalizeRound>) -> Result<()> {
        let round = &mut ctx.accounts.round_state;
        require!(
            ctx.accounts.admin.key() == round.admin,
            DFError::Unauthorized
        );

        require!(round.final_stealth_triggered, DFError::FinalRevealNotTriggered);
        require!(!round.is_finalized, DFError::AlreadyFinalized);

        round.is_active = false;
        round.is_finalized = true;

        msg!("Round {} finalized. Prize pool: {} lamports", round.round_id, round.prize_pool);
        Ok(())
    }

    /// Player claims prize based on final rank
    pub fn claim_prize(ctx: Context<ClaimPrize>, rank: u8) -> Result<()> {
        let round = &ctx.accounts.round_state;
        require!(round.is_finalized, DFError::NotFinalized);
        require!(rank >= 1 && rank <= 10, DFError::InvalidRank);

        let player = &mut ctx.accounts.player_state;
        require!(!player.has_claimed, DFError::AlreadyClaimed);

        let prize_pool = round.prize_pool;

        let prize_pct: u64 = match rank {
            1 => 40,
            2 => 20,
            3 => 10,
            4..=10 => 2,
            _ => return Err(DFError::InvalidRank.into()),
        };

        let prize_amount = prize_pool * prize_pct / 100;

        let round_id_bytes = round.round_id.to_le_bytes();
        let seeds = &[
            b"prize_pool".as_ref(),
            round_id_bytes.as_ref(),
            &[ctx.bumps.prize_pool],
        ];
        let signer_seeds = &[&seeds[..]];

        system_program::transfer(
            CpiContext::new_with_signer(
                ctx.accounts.system_program.to_account_info(),
                system_program::Transfer {
                    from: ctx.accounts.prize_pool.to_account_info(),
                    to: ctx.accounts.player.to_account_info(),
                },
                signer_seeds,
            ),
            prize_amount,
        )?;

        player.has_claimed = true;

        msg!("Player {} claimed rank {} prize: {} lamports",
            ctx.accounts.player.key(), rank, prize_amount);
        Ok(())
    }

    /// Forced fog-reveal batch — admin can run at any time; anyone may run after fog_end_time.
    pub fn reveal_fog_batch(
        ctx: Context<RevealFogBatch>,
        reveals: Vec<FogReveal>,
    ) -> Result<()> {
        let round_admin = ctx.accounts.round_state.admin;
        let fog_end_time = ctx.accounts.round_state.fog_end_time;
        let round_id = ctx.accounts.round_state.round_id;

        let clock = Clock::get()?;
        let now = clock.unix_timestamp;
        let is_admin = ctx.accounts.caller.key() == round_admin;
        require!(is_admin || now >= fog_end_time, DFError::Unauthorized);

        let round_id_bytes = round_id.to_le_bytes();
        let program_id = ctx.program_id;
        let remaining = ctx.remaining_accounts;
        let mut successful: u64 = 0;

        for (i, reveal) in reveals.iter().enumerate() {
            let base = i.checked_mul(3).unwrap();
            if base + 2 >= remaining.len() {
                msg!("Insufficient remaining accounts for reveal index {}", i);
                break;
            }
            let fleet_ai = &remaining[base];
            let planet_ai = &remaining[base + 1];
            let player_ai = &remaining[base + 2];

            let dep_bytes = reveal.fleet_departure_time.to_le_bytes();
            let (expected_fleet_pda, _bump) = Pubkey::find_program_address(
                &[
                    b"fleet",
                    round_id_bytes.as_ref(),
                    reveal.fleet_owner.as_ref(),
                    dep_bytes.as_ref(),
                ],
                program_id,
            );
            if expected_fleet_pda != *fleet_ai.key {
                msg!("Fleet PDA mismatch at reveal {}", i);
                continue;
            }

            let mut fleet: InFlightFleet = {
                let data = fleet_ai.try_borrow_data()?;
                match InFlightFleet::try_deserialize(&mut &data[..]) {
                    Ok(f) => f,
                    Err(_) => {
                        msg!("Failed to deserialize fleet at reveal {}", i);
                        continue;
                    }
                }
            };

            if fleet.is_revealed || fleet.is_expired {
                continue;
            }

            let expected_hash = anchor_lang::solana_program::hash::hashv(&[
                &reveal.to_planet_id.to_le_bytes(),
                &fleet.departure_time.to_le_bytes(),
                fleet.owner.as_ref(),
            ]);
            if expected_hash.to_bytes() != fleet.move_hash {
                msg!("Hash mismatch for reveal {}", i);
                continue;
            }

            let planet_id_bytes = reveal.to_planet_id.to_le_bytes();
            let (expected_planet_pda, _bump) = Pubkey::find_program_address(
                &[b"planet", round_id_bytes.as_ref(), planet_id_bytes.as_ref()],
                program_id,
            );
            if expected_planet_pda != *planet_ai.key {
                msg!("Planet PDA mismatch at reveal {}", i);
                continue;
            }

            let (expected_player_pda, _bump) = Pubkey::find_program_address(
                &[b"player", round_id_bytes.as_ref(), fleet.owner.as_ref()],
                program_id,
            );
            if expected_player_pda != *player_ai.key {
                msg!("Player PDA mismatch at reveal {}", i);
                continue;
            }

            let mut planet: PlanetState = {
                let data = planet_ai.try_borrow_data()?;
                match PlanetState::try_deserialize(&mut &data[..]) {
                    Ok(p) => p,
                    Err(_) => {
                        msg!("Failed to deserialize planet at reveal {}", i);
                        continue;
                    }
                }
            };
            let mut attacker: PlayerState = {
                let data = player_ai.try_borrow_data()?;
                match PlayerState::try_deserialize(&mut &data[..]) {
                    Ok(p) => p,
                    Err(_) => {
                        msg!("Failed to deserialize player at reveal {}", i);
                        continue;
                    }
                }
            };

            let fleet_owner = fleet.owner;
            let attacker_pop = fleet.population;
            if planet.owner == fleet_owner {
                planet.population = (planet.population + attacker_pop)
                    .min(planet.population_cap);
            } else {
                let defense_factor = planet.defense;
                let effective_defense = planet
                    .population
                    .saturating_mul(defense_factor)
                    .saturating_div(100);
                if attacker_pop > effective_defense {
                    let remaining_attackers = attacker_pop - effective_defense;
                    planet.owner = fleet_owner;
                    planet.population = remaining_attackers.min(planet.population_cap);
                    planet.last_updated = now;
                    attacker.score = attacker
                        .score
                        .saturating_add(planet.level as u64 + 1);
                } else if defense_factor > 0 {
                    let remaining_defenders = effective_defense - attacker_pop;
                    planet.population = (remaining_defenders * 100 / defense_factor)
                        .min(planet.population_cap);
                    planet.last_updated = now;
                }
            }

            fleet.is_revealed = true;
            fleet.revealed_to_planet_id = reveal.to_planet_id;

            {
                let mut data = planet_ai.try_borrow_mut_data()?;
                let mut writer: &mut [u8] = &mut data;
                planet.try_serialize(&mut writer)?;
            }
            {
                let mut data = player_ai.try_borrow_mut_data()?;
                let mut writer: &mut [u8] = &mut data;
                attacker.try_serialize(&mut writer)?;
            }
            {
                let mut data = fleet_ai.try_borrow_mut_data()?;
                let mut writer: &mut [u8] = &mut data;
                fleet.try_serialize(&mut writer)?;
            }

            successful = successful.saturating_add(1);
        }

        emit!(FogBatchRevealed {
            round_id,
            reveals_processed: successful,
            timestamp: now,
        });

        msg!("reveal_fog_batch: {} of {} processed", successful, reveals.len());
        Ok(())
    }

    /// Admin-only: sweep unrevealed ghost fleets after fog_end_time + 24h.
    pub fn expire_ghost_fleets(
        ctx: Context<ExpireGhostFleets>,
        fleet_keys: Vec<Pubkey>,
    ) -> Result<()> {
        let round_admin = ctx.accounts.round_state.admin;
        let fog_end_time = ctx.accounts.round_state.fog_end_time;
        let round_id = ctx.accounts.round_state.round_id;

        require!(ctx.accounts.caller.key() == round_admin, DFError::Unauthorized);

        let clock = Clock::get()?;
        let now = clock.unix_timestamp;
        require!(now >= fog_end_time + 86400, DFError::Unauthorized);

        let remaining = ctx.remaining_accounts;

        for (i, fleet_key) in fleet_keys.iter().enumerate() {
            let base = i.checked_mul(2).unwrap();
            if base + 1 >= remaining.len() {
                msg!("Insufficient remaining accounts for fleet index {}", i);
                break;
            }
            let fleet_ai = &remaining[base];
            let owner_ai = &remaining[base + 1];

            if fleet_ai.key != fleet_key {
                msg!("Fleet account key mismatch at index {}", i);
                continue;
            }

            let mut fleet: InFlightFleet = {
                let data = fleet_ai.try_borrow_data()?;
                if data.len() < 8 {
                    continue;
                }
                match InFlightFleet::try_deserialize(&mut &data[..]) {
                    Ok(f) => f,
                    Err(_) => continue,
                }
            };

            if fleet.is_revealed || fleet.is_expired {
                continue;
            }
            if now < fleet.arrival_time {
                continue;
            }
            if fleet.owner != *owner_ai.key {
                msg!("Owner mismatch at fleet index {}", i);
                continue;
            }

            fleet.is_expired = true;
            {
                let mut data = fleet_ai.try_borrow_mut_data()?;
                let mut writer: &mut [u8] = &mut data;
                fleet.try_serialize(&mut writer)?;
            }

            // Close the fleet PDA: drain lamports to owner, zero data
            let lamports = fleet_ai.lamports();
            **fleet_ai.try_borrow_mut_lamports()? = 0;
            **owner_ai.try_borrow_mut_lamports()? = owner_ai
                .lamports()
                .checked_add(lamports)
                .unwrap();
            {
                let mut data = fleet_ai.try_borrow_mut_data()?;
                for byte in data.iter_mut() {
                    *byte = 0;
                }
            }

            emit!(FleetExpired {
                fleet_id: *fleet_key,
                owner: fleet.owner,
                round_id,
                timestamp: now,
            });
        }

        Ok(())
    }

    /// Read-only view instruction for the replay engine.
    ///
    /// Fetches and emits a single MoveRecord by (round_id, player, move_index).
    /// Use client-side getProgramAccounts to enumerate all moves, then call this
    /// per record to verify integrity and surface the full history.
    ///
    /// This instruction makes NO state changes.
    pub fn get_player_move_history(
        ctx: Context<GetPlayerMoveHistory>,
        round_id: u64,
        player: Pubkey,
        move_index: u32,
    ) -> Result<()> {
        let record = &ctx.accounts.move_record;

        // Sanity: ensure the record matches what was requested
        require_eq!(record.round_id, round_id);
        require_keys_eq!(record.player, player);
        require_eq!(record.move_index, move_index);

        emit!(MoveHistoryEntry {
            round_id: record.round_id,
            player: record.player,
            move_index: record.move_index,
            move_hash: record.move_hash,
            from_planet_id: record.from_planet_id,
            population_sent: record.population_sent,
            departure_time: record.departure_time,
            is_fog_move: record.is_fog_move,
            perma_store_key: record.perma_store_key,
            slot: record.slot,
        });

        msg!(
            "MoveRecord [{}/{}#{}]: from_planet={} pop={} slot={} fog={}",
            round_id, player, move_index,
            record.from_planet_id, record.population_sent, record.slot, record.is_fog_move
        );

        Ok(())
    }

    // ──────────────────────────────────────────────────────────────────────────
    // CLOSE INSTRUCTIONS — Admin-only rent reclamation after round finalization
    // ──────────────────────────────────────────────────────────────────────────

    /// Admin closes a player state PDA after the round is finalized.
    /// Player state rent is sent to the admin wallet.
    pub fn close_player_state(ctx: Context<ClosePlayerState>, round_id: u64) -> Result<()> {
        let round = &ctx.accounts.round_state;
        require!(
            ctx.accounts.admin.key() == round.admin,
            DFError::Unauthorized
        );
        require_eq!(ctx.accounts.player_state.round_id, round_id);
        require!(round.is_finalized, DFError::NotFinalized);
        msg!(
            "Closed player state for {} in round {} — rent reclaimed to admin",
            ctx.accounts.player_state.wallet, round_id
        );
        Ok(())
    }

    /// Admin closes a planet PDA after the round is finalized.
    /// Planet rent is sent to the admin wallet.
    pub fn close_planet(ctx: Context<ClosePlanet>, round_id: u64, planet_id: u64) -> Result<()> {
        let round = &ctx.accounts.round_state;
        require!(
            ctx.accounts.admin.key() == round.admin,
            DFError::Unauthorized
        );
        require_eq!(ctx.accounts.planet.round_id, round_id);
        require_eq!(ctx.accounts.planet.planet_id, planet_id);
        require!(round.is_finalized, DFError::NotFinalized);
        msg!(
            "Closed planet {} in round {} — rent reclaimed to admin",
            planet_id, round_id
        );
        Ok(())
    }

    /// Admin closes the round state PDA after finalization.
    /// Round must be finalized. Admin is verified via `has_one` constraint.
    pub fn close_round(ctx: Context<CloseRound>, round_id: u64) -> Result<()> {
        let round = &ctx.accounts.round_state;
        require!(round.is_finalized, DFError::NotFinalized);
        msg!(
            "Closed round {} state — rent reclaimed to admin",
            round_id
        );
        Ok(())
    }

    /// Admin closes a fleet PDA after the round is finalized.
    /// Fleet rent is sent to the admin wallet.
    pub fn close_fleet(ctx: Context<CloseFleet>, round_id: u64, fleet_id: u64) -> Result<()> {
        let round = &ctx.accounts.round_state;
        require!(
            ctx.accounts.admin.key() == round.admin,
            DFError::Unauthorized
        );
        require_eq!(ctx.accounts.fleet.round_id, round_id);
        require_eq!(ctx.accounts.fleet.fleet_id, fleet_id);
        require!(round.is_finalized, DFError::NotFinalized);
        msg!(
            "Closed fleet {} in round {} — rent reclaimed to admin",
            fleet_id, round_id
        );
        Ok(())
    }

    /// Drain prize pool from round — uses invoke_signed with the CORRECT prize pool bump.
    /// The earlier failure was because round.bump was used instead of prize_pool\'s own bump.
    pub fn drain_prize_pool(ctx: Context<DrainPrizePool>) -> Result<()> {
        let amt = ctx.accounts.prize_pool.to_account_info().lamports();
        if amt > MINIMUM_RENT_EXEMPT {
            let transfer = amt - MINIMUM_RENT_EXEMPT;
            let round_id = ctx.accounts.round.round_id;

            // Compute the CORRECT prize pool bump — NOT round.bump!
            let (_, prize_pool_bump) = anchor_lang::solana_program::pubkey::Pubkey::find_program_address(
                &[b"prize_pool", &round_id.to_le_bytes()],
                &crate::ID,
            );

            let seeds: &[&[u8]] = &[
                b"prize_pool",
                &round_id.to_le_bytes(),
                &[prize_pool_bump],
            ];

            anchor_lang::solana_program::program::invoke_signed(
                &anchor_lang::solana_program::system_instruction::transfer(
                    &ctx.accounts.prize_pool.key(),
                    &ctx.accounts.admin.key(),
                    transfer,
                ),
                &[
                    ctx.accounts.prize_pool.to_account_info(),
                    ctx.accounts.admin.to_account_info(),
                    ctx.accounts.system_program.to_account_info(),
                ],
                &[&seeds[..]],
            )?;
        }
        Ok(())
    }

    // ──────────────────────────────────────────────────────────────────────────
    // PROSPECTING, BOOSTS, ARTIFACTS — Dark Forest X1 v2 additions
    // ──────────────────────────────────────────────────────────────────────────

    /// Prospect a planet to increase silver capacity and enable passive silver growth.
    /// Costs silver + move fee. Max 5 prospects per planet.
    pub fn prospect_planet(ctx: Context<ProspectPlanet>) -> Result<()> {
        let round = &ctx.accounts.round_state;
        require!(round.is_active, DFError::RoundNotActive);

        let planet = &mut ctx.accounts.planet;
        let player_state = &mut ctx.accounts.player_state;

        require!(
            planet.owner == ctx.accounts.player.key(),
            DFError::Unauthorized
        );
        require!(planet.prospect_count < MAX_PROSPECTS, DFError::MaxProspectsReached);

        let clock = Clock::get()?;
        let now = clock.unix_timestamp;

        // Apply passive silver growth before charging
        let current_silver = calculate_current_silver(planet, now);
        require!(current_silver >= PROSPECT_SILVER_COST, DFError::InsufficientSilver);

        let move_fee = calculate_move_fee(player_state.moves_this_round);

        // Charge move fee to treasury
        system_program::transfer(
            CpiContext::new(
                ctx.accounts.system_program.to_account_info(),
                system_program::Transfer {
                    from: ctx.accounts.player.to_account_info(),
                    to: ctx.accounts.treasury.to_account_info(),
                },
            ),
            move_fee,
        )?;

        ctx.accounts.round_state.move_fees_collected =
            ctx.accounts.round_state.move_fees_collected.checked_add(move_fee).unwrap();

        // Update silver (apply growth, charge cost)
        planet.silver = current_silver.checked_sub(PROSPECT_SILVER_COST).unwrap();

        // Increase capacity and set growth rate
        planet.silver_capacity = planet
            .silver_capacity
            .checked_add(PROSPECT_SILVER_CAPACITY_INCREASE)
            .unwrap();
        planet.silver_per_sec = planet
            .silver_per_sec
            .checked_add(PROSPECT_SILVER_PER_SEC)
            .unwrap();

        planet.prospect_count = planet.prospect_count.checked_add(1).unwrap();
        planet.last_prospect_time = now;
        planet.last_updated = now;

        player_state.moves_this_round = player_state.moves_this_round.checked_add(1).unwrap();

        emit!(PlanetProspected {
            planet_id: planet.planet_id,
            owner: ctx.accounts.player.key(),
            prospect_count: planet.prospect_count,
            silver_capacity: planet.silver_capacity,
            silver_per_sec: planet.silver_per_sec,
            timestamp: now,
        });

        msg!(
            "Planet {} prospected ({} / {}). Capacity: {}, Rate: {}/sec",
            planet.planet_id,
            planet.prospect_count,
            MAX_PROSPECTS,
            planet.silver_capacity,
            planet.silver_per_sec
        );
        Ok(())
    }

    /// Apply a temporary boost to a planet. Costs silver + move fee.
    /// boost_type: 0=Speed, 1=Range, 2=Defense, 3=Trade
    pub fn apply_boost(ctx: Context<ApplyBoost>, boost_type: u8) -> Result<()> {
        let round = &ctx.accounts.round_state;
        require!(round.is_active, DFError::RoundNotActive);

        require!(boost_type <= 3, DFError::InvalidBoostType);

        let planet = &mut ctx.accounts.planet;
        let player_state = &mut ctx.accounts.player_state;

        require!(
            planet.owner == ctx.accounts.player.key(),
            DFError::Unauthorized
        );
        require!(
            planet.num_active_boosts < MAX_ACTIVE_BOOSTS,
            DFError::MaxBoostsActive
        );

        let clock = Clock::get()?;
        let now = clock.unix_timestamp;

        // Determine silver cost based on boost type
        let boost_cost: u64 = match boost_type {
            0 => BOOST_COST_SPEED,
            1 => BOOST_COST_RANGE,
            2 => BOOST_COST_DEFENSE,
            3 => BOOST_COST_TRADE,
            _ => return Err(DFError::InvalidBoostType.into()),
        };

        // Apply passive silver growth first
        let current_silver = calculate_current_silver(planet, now);
        require!(current_silver >= boost_cost, DFError::InsufficientSilver);

        let move_fee = calculate_move_fee(player_state.moves_this_round);

        // Charge move fee to treasury
        system_program::transfer(
            CpiContext::new(
                ctx.accounts.system_program.to_account_info(),
                system_program::Transfer {
                    from: ctx.accounts.player.to_account_info(),
                    to: ctx.accounts.treasury.to_account_info(),
                },
            ),
            move_fee,
        )?;

        ctx.accounts.round_state.move_fees_collected =
            ctx.accounts.round_state.move_fees_collected.checked_add(move_fee).unwrap();

        // Charge silver
        planet.silver = current_silver.checked_sub(boost_cost).unwrap();

        // Find an empty boost slot and insert
        let boost_enum: BoostType = match boost_type {
            0 => BoostType::Speed,
            1 => BoostType::Range,
            2 => BoostType::Defense,
            _ => BoostType::Trade,
        };

        let new_boost = Boost {
            boost_type: boost_enum,
            applied_at: now,
            duration: BOOST_DURATION_SECONDS,
        };

        let idx = planet.num_active_boosts as usize;
        planet.active_boosts[idx] = new_boost;
        planet.num_active_boosts = planet.num_active_boosts.checked_add(1).unwrap();

        player_state.moves_this_round = player_state.moves_this_round.checked_add(1).unwrap();

        emit!(BoostApplied {
            planet_id: planet.planet_id,
            owner: ctx.accounts.player.key(),
            boost_type,
            applied_at: now,
            duration: BOOST_DURATION_SECONDS,
        });

        msg!(
            "Boost {:?} applied to planet {} for {} sec. Cost: {} silver.",
            boost_enum,
            planet.planet_id,
            BOOST_DURATION_SECONDS,
            boost_cost
        );
        Ok(())
    }

    /// Attempt to discover an artifact on a planet. Costs silver.
    /// Uses pseudo-random discovery chance based on slot + planet_id.
    pub fn discover_artifact(ctx: Context<DiscoverArtifact>) -> Result<()> {
        let round = &ctx.accounts.round_state;
        require!(round.is_active, DFError::RoundNotActive);

        let planet = &mut ctx.accounts.planet;
        let player_state = &mut ctx.accounts.player_state;

        require!(
            planet.owner == ctx.accounts.player.key(),
            DFError::Unauthorized
        );
        require!(planet.artifact.is_none(), DFError::ArtifactAlreadyDiscovered);

        let clock = Clock::get()?;
        let now = clock.unix_timestamp;

        // Apply passive silver growth
        let current_silver = calculate_current_silver(planet, now);
        require!(
            current_silver >= ARTIFACT_DISCOVER_COST,
            DFError::InsufficientSilver
        );

        let move_fee = calculate_move_fee(player_state.moves_this_round);

        // Charge move fee to treasury
        system_program::transfer(
            CpiContext::new(
                ctx.accounts.system_program.to_account_info(),
                system_program::Transfer {
                    from: ctx.accounts.player.to_account_info(),
                    to: ctx.accounts.treasury.to_account_info(),
                },
            ),
            move_fee,
        )?;

        ctx.accounts.round_state.move_fees_collected =
            ctx.accounts.round_state.move_fees_collected.checked_add(move_fee).unwrap();

        // Charge silver
        planet.silver = current_silver.checked_sub(ARTIFACT_DISCOVER_COST).unwrap();
        player_state.moves_this_round = player_state.moves_this_round.checked_add(1).unwrap();

        // Pseudo-random discovery roll
        let slot = clock.slot;
        let seed = slot
            .wrapping_add(planet.planet_id)
            .wrapping_mul(now as u64);
        let roll = seed % 100;

        if roll < DISCOVERY_BASE_CHANCE {
            let artifact_type = roll_artifact_type(seed);
            let rarity = roll_rarity(seed);

            planet.artifact = Some(Artifact {
                artifact_type,
                rarity,
                planet_id: planet.planet_id,
                equipped: false,
                discovered_at: now,
            });

            emit!(ArtifactDiscovered {
                planet_id: planet.planet_id,
                owner: ctx.accounts.player.key(),
                artifact_type: artifact_type as u8,
                rarity: rarity as u8,
                discovered_at: now,
            });

            msg!(
                "Artifact {:?} ({:?}) discovered on planet {}!",
                artifact_type,
                rarity,
                planet.planet_id
            );
        } else {
            msg!(
                "No artifact found on planet {}. Rolled {} (need < {}).",
                planet.planet_id,
                roll,
                DISCOVERY_BASE_CHANCE
            );
        }

        Ok(())
    }

    /// Equip an already-discovered artifact on a planet to activate its bonuses.
    pub fn equip_artifact(ctx: Context<EquipArtifact>) -> Result<()> {
        let planet = &mut ctx.accounts.planet;

        require!(
            planet.owner == ctx.accounts.player.key(),
            DFError::Unauthorized
        );

        // Extract what we need before the mutable borrow on artifact
        let planet_id = planet.planet_id;
        let artifact = planet
            .artifact
            .as_mut()
            .ok_or(DFError::NoArtifactFound)?;
        require!(!artifact.equipped, DFError::ArtifactAlreadyEquipped);

        artifact.equipped = true;
        let artifact_type = artifact.artifact_type as u8;
        let rarity = artifact.rarity as u8;

        let clock = Clock::get()?;
        emit!(ArtifactEquipped {
            planet_id,
            artifact_type,
            rarity,
            timestamp: clock.unix_timestamp,
        });

        msg!(
            "Artifact {:?} ({:?}) equipped on planet {}.",
            artifact.artifact_type,
            artifact.rarity,
            planet_id
        );
        Ok(())
    }

    /// Unequip an artifact, removing its bonuses from the planet.
    pub fn unequip_artifact(ctx: Context<UnequipArtifact>) -> Result<()> {
        let planet = &mut ctx.accounts.planet;

        require!(
            planet.owner == ctx.accounts.player.key(),
            DFError::Unauthorized
        );

        let planet_id = planet.planet_id;
        let artifact = planet
            .artifact
            .as_mut()
            .ok_or(DFError::NoArtifactFound)?;
        require!(artifact.equipped, DFError::ArtifactNotEquipped);

        artifact.equipped = false;
        let artifact_type = artifact.artifact_type as u8;
        let rarity = artifact.rarity as u8;

        let clock = Clock::get()?;
        emit!(ArtifactUnequipped {
            planet_id,
            artifact_type,
            rarity,
            timestamp: clock.unix_timestamp,
        });

        msg!(
            "Artifact {:?} ({:?}) unequipped from planet {}.",
            artifact.artifact_type,
            artifact.rarity,
            planet_id
        );
        Ok(())
    }

    /// Create a wormhole link between two planets owned by the same player.
    /// Requires at least one planet to be SpacetimeRip type.
    /// Costs 500 silver. Enables instant fleet travel between linked planets.
    pub fn create_wormhole(
        ctx: Context<CreateWormhole>,
        planet_a_id: u64,
        planet_b_id: u64,
        sorted_a: Pubkey,
        sorted_b: Pubkey,
    ) -> Result<()> {
        let round = &ctx.accounts.round_state;
        require!(round.is_active, DFError::RoundNotActive);

        let planet_a = &ctx.accounts.planet_a;
        let planet_b = &ctx.accounts.planet_b;

        // Both planets must be owned by the same player
        require!(
            planet_a.owner == ctx.accounts.player.key()
                && planet_b.owner == ctx.accounts.player.key(),
            DFError::WormholeOwnerMismatch
        );

        // At least one planet must be SpacetimeRip
        require!(
            planet_a.planet_type == PlanetType::SpacetimeRip
                || planet_b.planet_type == PlanetType::SpacetimeRip,
            DFError::NotSpacetimeRip
        );

        // Cannot wormhole to self
        require!(planet_a_id != planet_b_id, DFError::WormholeSamePlanet);

        // Verify sorted keys match the actual planet keys
        let mut keys = [planet_a.key(), planet_b.key()];
        keys.sort();
        require!(
            keys[0] == sorted_a && keys[1] == sorted_b,
            DFError::Unauthorized
        );

        // Charge silver
        let clock = Clock::get()?;
        let now = clock.unix_timestamp;
        let current_silver = calculate_current_silver(planet_a, now);
        require!(current_silver >= WORMHOLE_SILVER_COST, DFError::InsufficientSilver);

        // Deduct silver from planet_a
        let planet_a_mut = &mut ctx.accounts.planet_a;
        planet_a_mut.silver = current_silver.checked_sub(WORMHOLE_SILVER_COST).unwrap();
        planet_a_mut.last_updated = now;

        // Create wormhole pair
        let wormhole = &mut ctx.accounts.wormhole_pair;
        wormhole.planet_a = keys[0];
        wormhole.planet_b = keys[1];
        wormhole.owner = ctx.accounts.player.key();
        wormhole.round_id = round.round_id;
        wormhole.active = true;
        wormhole.bump = ctx.bumps.wormhole_pair;

        emit!(WormholeCreated {
            planet_a: keys[0],
            planet_b: keys[1],
            owner: ctx.accounts.player.key(),
            round_id: round.round_id,
            timestamp: now,
        });

        msg!(
            "Wormhole created between planet {} and {}",
            planet_a_id,
            planet_b_id
        );
        Ok(())
    }

    /// Set a cosmetic hat (tag) on a planet. No cost, owner-only, max 32 bytes.
    pub fn set_hat(ctx: Context<SetHat>, hat: String) -> Result<()> {
        let planet = &mut ctx.accounts.planet;

        require!(
            planet.owner == ctx.accounts.player.key(),
            DFError::Unauthorized
        );
        require!(hat.len() <= 32, DFError::HatTooLong);

        let planet_id = planet.planet_id;
        planet.hat = hat.clone();

        emit!(HatSet {
            planet_id,
            owner: ctx.accounts.player.key(),
            hat,
        });

        msg!("Planet {} hat set", planet_id);
        Ok(())
    }
}

// ─── Events ───────────────────────────────────────────────────────────────────

#[event]
pub struct StealthModeChanged {
    pub round_id: u64,
    pub is_dark: bool,
    pub timestamp: i64,
}

#[event]
pub struct FinalReveal {
    pub round_id: u64,
    pub timestamp: i64,
    pub total_players: u32,
}

#[event]
pub struct FogBatchRevealed {
    pub round_id: u64,
    pub reveals_processed: u64,
    pub timestamp: i64,
}

#[event]
pub struct FleetExpired {
    pub fleet_id: Pubkey,
    pub owner: Pubkey,
    pub round_id: u64,
    pub timestamp: i64,
}

/// Emitted at launch_fleet time for every move. Indexes the full Move Registry.
#[event]
pub struct MoveRecordCreated {
    pub round_id: u64,
    pub player: Pubkey,
    pub move_index: u32,
    pub move_hash: [u8; 32],
    pub from_planet_id: u64,
    pub population_sent: u64,
    pub departure_time: i64,
    pub is_fog_move: bool,
    pub slot: u64,
}

/// Emitted by get_player_move_history for replay engine consumption.
#[event]
pub struct MoveHistoryEntry {
    pub round_id: u64,
    pub player: Pubkey,
    pub move_index: u32,
    pub move_hash: [u8; 32],
    pub from_planet_id: u64,
    pub population_sent: u64,
    pub departure_time: i64,
    pub is_fog_move: bool,
    pub perma_store_key: Pubkey,
    pub slot: u64,
}

// ─── Prospecting / Boost / Artifact Events ────────────────────────────────────

#[event]
pub struct PlanetProspected {
    pub planet_id: u64,
    pub owner: Pubkey,
    pub prospect_count: u8,
    pub silver_capacity: u64,
    pub silver_per_sec: u64,
    pub timestamp: i64,
}

#[event]
pub struct BoostApplied {
    pub planet_id: u64,
    pub owner: Pubkey,
    pub boost_type: u8,
    pub applied_at: i64,
    pub duration: i64,
}

#[event]
pub struct ArtifactDiscovered {
    pub planet_id: u64,
    pub owner: Pubkey,
    pub artifact_type: u8,
    pub rarity: u8,
    pub discovered_at: i64,
}

#[event]
pub struct ArtifactEquipped {
    pub planet_id: u64,
    pub artifact_type: u8,
    pub rarity: u8,
    pub timestamp: i64,
}

#[event]
pub struct ArtifactUnequipped {
    pub planet_id: u64,
    pub artifact_type: u8,
    pub rarity: u8,
    pub timestamp: i64,
}

// ─── Upgrade / Wormhole / Hat Events ──────────────────────────────────────────

#[event]
pub struct PlanetUpgraded {
    pub planet_id: u64,
    pub owner: Pubkey,
    pub branch: u8,
    pub new_level: u8,
    pub silver_cost: u64,
    pub timestamp: i64,
}

#[event]
pub struct WormholeCreated {
    pub planet_a: Pubkey,
    pub planet_b: Pubkey,
    pub owner: Pubkey,
    pub round_id: u64,
    pub timestamp: i64,
}

#[event]
pub struct HatSet {
    pub planet_id: u64,
    pub owner: Pubkey,
    pub hat: String,
}

