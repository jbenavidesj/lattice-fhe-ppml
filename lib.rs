//! Research code for the doctoral lattice-based FHE project.
//!
//! The modules currently expose reference arithmetic components. They do not
//! yet constitute a BFV encryption scheme or a complete FHE implementation.

pub mod arithmetic_reference;
pub mod asymred;
pub mod modular_polynomial;
pub mod polynomial;

#[path = "src/big_uint32.rs"]
pub mod big_uint32;
#[path = "src/rns_extended_tensor.rs"]
pub mod rns_extended_tensor;
#[path = "src/rns_multiprecision_base_extension.rs"]
pub mod rns_multiprecision_base_extension;
#[path = "src/rns_negacyclic_tensor.rs"]
pub mod rns_negacyclic_tensor;

#[path = "src/bfv_decryption_reference.rs"]
pub mod bfv_decryption_reference;
#[path = "src/bfv_noise_bounds.rs"]
pub mod bfv_noise_bounds;
#[path = "src/bfv_scale_round.rs"]
pub mod bfv_scale_round;
#[path = "src/bfv_tensor_scale_round.rs"]
pub mod bfv_tensor_scale_round;

#[path = "src/bfv_encryption_reference.rs"]
pub mod bfv_encryption_reference;
