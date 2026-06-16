# blood_drive_signup

## Project Title
blood_drive_signup

## Project Description
blood_drive_signup is a Soroban smart contract that helps community organizers coordinate local blood drives on the Stellar blockchain. A coordinator opens a drive event with a defined location and capacity, donors sign up by declaring their blood type, and the coordinator confirms attendance after the event. The contract enforces capacity on-chain and prevents double sign-ups, giving organizers a tamper-proof, auditable ledger of participants without depending on any central ticketing service.

## Project Vision
Blood supplies in many regions depend on small, volunteer-run drives. We want to give those organizers a lightweight coordination tool that is transparent, censorship-resistant, and cheap to operate. By anchoring event metadata and signups on Stellar, blood_drive_signup can grow into a backbone for community healthcare logistics that works the same way for a hospital in Hanoi, a mosque in Cairo, or a school in São Paulo. The long-term goal is a composable, open standard that any healthcare project can build on top of.

## Key Features
- Open drive events with capacity: a coordinator authenticates and registers a new drive with a location label and a maximum number of donors.
- Donor signups with blood type: donors submit their blood type (e.g. `O_POS`, `A_NEG`) and are recorded at most once per drive.
- Capacity enforcement: the contract refuses new signups as soon as a drive reaches its declared capacity, so organizers cannot be over-booked.
- Attendance confirmation: only the drive's original coordinator can mark a donor as attended after the event, and only if the donor was signed up.
- Read-only views: anyone can call `signup_count`, `is_full`, `get_drive`, `has_attended`, and `blood_type_of` for transparent auditing.
- Authoritative authentication: every state-changing call uses `require_auth()`, binding operations to Stellar accounts and preventing impersonation.

## Contract

- **Network:** Stellar Testnet (Public)
- **Scope:** healthcare dApp — see `contracts/blood_drive_signup/src/lib.rs` for the full blood_drive_signup business logic.
- **Functions exposed:** see `Key Features` above and the `pub fn` list in `lib.rs`.
- **Contract ID:** CBP7VXHZDS232QBHGX42BKS26UXKJHS5T77NV5BIIAAMUG57LPB4QWG5
- **Explorer template:** https://stellar.expert/explorer/testnet/tx/133233691e3b1b974a9d1edb75db4dfaf41fca6c012040c8e546aad79ebc1c99
- **Screenshot of deployed contract on Stellar Expert:**
![screenshot](https://ibb.co/VcYXKYZb)


## Future Scope
- Token incentives: reward donors with a small XLM or custom token transfer once attendance is confirmed.
- Off-chain notifications: index contract events to send email or push notifications when nearby drives open or fill up.
- Hospital integrations: let blood banks query the contract for upcoming drives in their service area and the blood types being collected.
- Multi-organizer drives: allow several co-coordinators to share administrative rights for large events.
- Waitlists: when a drive is full, donors can join a queue and be promoted automatically if a slot opens.
- Privacy-preserving eligibility: add zero-knowledge attestations so donors can prove medical eligibility without exposing their history on-chain.
- Cross-chain coordination: bridge to other networks so organizers running drives in different regions can share a single participant identity.

## Profile

- **Name:** <!-- Fill github name -->
- **Project:** `blood_drive_signup` (healthcare)
- **Built with:** Soroban SDK 25, Rust, Stellar Testnet
