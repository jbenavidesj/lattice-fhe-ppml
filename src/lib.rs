//! Research reference arithmetic for lattice-based FHE and privacy-preserving ML.
//!
//! These modules expose transparent arithmetic and correctness references.
//! They are not, by themselves, a production-ready or cryptographically
//! secure BFV implementation.

pub mod big_uint32;
pub mod bfv_decryption_reference;
pub mod bfv_encryption_reference;
pub mod bfv_noise_bounds;
pub mod bfv_scale_round;
pub mod bfv_tensor_scale_round;
pub mod bfv_modular_tensor_scale_round;
pub mod rns_exact_base_extension;
pub mod rns_extended_tensor;
pub mod rns_multiprecision_base_extension;
pub mod rns_negacyclic_tensor;
