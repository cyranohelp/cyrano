//! CPace over ristretto255 with SHA-512, as draft-irtf-cfrg-cpace-21 defines
//! it, in its initiator-responder setting.

use curve25519_dalek::ristretto::{CompressedRistretto, RistrettoPoint};
use curve25519_dalek::scalar::Scalar;
use curve25519_dalek::traits::IsIdentity;
use sha2::{Digest, Sha512};

use crate::random_bytes::random_bytes;

/// The domain separation identifier of ristretto255.
const DSI: &[u8] = b"CPaceRistretto255";
/// SHA-512's input block size, which the generator string's padding fills.
const SHA512_BLOCK_SIZE: usize = 128;

/// `G.calculate_generator`: the generator that the password, the channel
/// identifier and the session identifier make.
pub(crate) fn calculate_generator(password: &[u8], channel_identifier: &[u8], session_id: &[u8]) -> RistrettoPoint {
    let hash: [u8; 64] = Sha512::digest(generator_string(password, channel_identifier, session_id)).into();
    RistrettoPoint::from_uniform_bytes(&hash)
}

fn generator_string(password: &[u8], channel_identifier: &[u8], session_id: &[u8]) -> Vec<u8> {
    let zero_padding_length =
        SHA512_BLOCK_SIZE.saturating_sub(1 + prepend_length(password).len() + prepend_length(DSI).len());
    length_value_concatenation(&[DSI, password, &vec![0; zero_padding_length], channel_identifier, session_id])
}

/// `G.sample_scalar`: 32 random bytes, little-endian, with the bits above
/// the group's 252 cleared.
pub(crate) fn sample_scalar() -> Scalar {
    let mut bytes: [u8; 32] = random_bytes();
    bytes[31] &= 0x0f;
    Scalar::from_bytes_mod_order(bytes)
}

/// `G.scalar_mult`: the public share of `scalar`.
pub(crate) fn scalar_mult(scalar: &Scalar, generator: &RistrettoPoint) -> [u8; 32] {
    (scalar * generator).compress().to_bytes()
}

/// `G.scalar_mult_vfy`, with the abort that its callers owe: `None` when the
/// other share does not decode, or the result is the identity.
pub(crate) fn scalar_mult_vfy(scalar: &Scalar, other_share: &[u8; 32]) -> Option<[u8; 32]> {
    let point = CompressedRistretto(*other_share).decompress()?;
    let secret_point = scalar * point;
    (!secret_point.is_identity()).then(|| secret_point.compress().to_bytes())
}

/// The intermediate session key `ISK`, with the initiator-responder
/// transcript: `A` is the initiator, `B` the responder.
pub(crate) fn intermediate_session_key(
    session_id: &[u8],
    secret_point: &[u8; 32],
    share_a: &[u8],
    associated_data_a: &[u8],
    share_b: &[u8],
    associated_data_b: &[u8],
) -> [u8; 64] {
    let isk_dsi = [DSI, b"_ISK"].concat();
    let mut hasher = Sha512::new();
    hasher.update(length_value_concatenation(&[&isk_dsi, session_id, secret_point]));
    hasher.update(length_value_concatenation(&[share_a, associated_data_a]));
    hasher.update(length_value_concatenation(&[share_b, associated_data_b]));
    hasher.finalize().into()
}

/// `lv_cat`: each part after its length.
pub(crate) fn length_value_concatenation(parts: &[&[u8]]) -> Vec<u8> {
    parts.iter().flat_map(|part| prepend_length(part)).collect()
}

/// `prepend_len`: the length in LEB128, then the data.
fn prepend_length(data: &[u8]) -> Vec<u8> {
    let mut encoded = Vec::with_capacity(data.len() + 2);
    let mut length = data.len();
    loop {
        // The low 7 bits of the length, with the high bit set while more
        // follow.
        let low_bits = (length & 0x7f) as u8;
        length >>= 7;
        encoded.push(if length == 0 { low_bits } else { low_bits | 0x80 });
        if length == 0 {
            break;
        }
    }
    encoded.extend_from_slice(data);
    encoded
}

/// The test vectors of the draft's appendix B.3, for ristretto255 and
/// SHA-512.
#[cfg(test)]
mod tests {
    use super::*;

    fn hex(text: &str) -> Vec<u8> {
        (0..text.len()).step_by(2).map(|index| u8::from_str_radix(&text[index..index + 2], 16).unwrap()).collect()
    }

    fn hex_array<const N: usize>(text: &str) -> [u8; N] {
        hex(text).try_into().unwrap()
    }

    #[test]
    fn prepend_length_encodes_128_in_two_bytes() {
        // Exercise
        let encoded = prepend_length(&(0..128).collect::<Vec<u8>>());

        // Verify
        assert_eq!(encoded[..3], [0x80, 0x01, 0x00]);
    }

    #[test]
    fn length_value_concatenation_matches_the_drafts_vector() {
        // Exercise
        let concatenation = length_value_concatenation(&[b"1234", b"5", b"", b"678"]);

        // Verify
        assert_eq!(concatenation, hex("043132333401350003363738"));
    }

    #[test]
    fn the_generator_matches_the_drafts_vector() {
        // Setup SUT
        let channel_identifier = hex("0b415f696e69746961746f720b425f726573706f6e646572");
        let session_id = hex("7e4b4791d6a8ef019b936c79fb7f2c57");

        // Exercise
        let generator = calculate_generator(b"Password", &channel_identifier, &session_id);

        // Verify
        assert_eq!(
            generator.compress().to_bytes(),
            hex_array::<32>("222b6b195fe84b1652badb6f6a3ae3d24341e7306967f0b8115b40d5698c7e56")
        );
    }

    #[test]
    fn the_initiators_share_matches_the_drafts_vector() {
        // Setup SUT
        let channel_identifier = hex("0b415f696e69746961746f720b425f726573706f6e646572");
        let session_id = hex("7e4b4791d6a8ef019b936c79fb7f2c57");
        let generator = calculate_generator(b"Password", &channel_identifier, &session_id);
        let scalar =
            Scalar::from_bytes_mod_order(hex_array("da3d23700a9e5699258aef94dc060dfda5ebb61f02a5ea77fad53f4ff0976d08"));

        // Exercise
        let share = scalar_mult(&scalar, &generator);

        // Verify
        assert_eq!(share, hex_array::<32>("d6bac480f2c386c394efc7c47adb9925dcd2630b64f240c50f8d0eec482b9157"));
    }

    #[test]
    fn the_responders_secret_point_matches_the_drafts_vector() {
        // Setup SUT
        let scalar =
            Scalar::from_bytes_mod_order(hex_array("d2316b454718c35362d83d69df6320f38578ed5984651435e2949762d900b80d"));
        let initiator_share = hex_array("d6bac480f2c386c394efc7c47adb9925dcd2630b64f240c50f8d0eec482b9157");

        // Exercise
        let secret_point = scalar_mult_vfy(&scalar, &initiator_share);

        // Verify
        assert_eq!(
            secret_point,
            Some(hex_array::<32>("80b69a8a76457ab6a4d7f887a4bf6b55a2f80ac19c333f917a05fc9887c8b40f"))
        );
    }

    #[test]
    fn the_intermediate_session_key_matches_the_drafts_vector() {
        // Setup SUT
        let session_id = hex("7e4b4791d6a8ef019b936c79fb7f2c57");
        let secret_point = hex_array("80b69a8a76457ab6a4d7f887a4bf6b55a2f80ac19c333f917a05fc9887c8b40f");
        let share_a = hex("d6bac480f2c386c394efc7c47adb9925dcd2630b64f240c50f8d0eec482b9157");
        let share_b = hex("3ea7e0b19560d7c0b0f5734f63b955286dfa8232b5ebe63324e2d9e7433f7258");

        // Exercise
        let intermediate_session_key =
            intermediate_session_key(&session_id, &secret_point, &share_a, b"ADa", &share_b, b"ADb");

        // Verify
        let expected = [
            "b69effbf61b51d56401c0f65601abe428de8206feaaf0e32198896dcae7b35cd",
            "2b38950a39dfd5d4a79164614c2984f7daa460b588c1e80c3fa2068af7900447",
        ];
        assert_eq!(intermediate_session_key, hex_array::<64>(&expected.concat()));
    }

    #[test]
    fn scalar_mult_vfy_of_a_valid_point_matches_the_drafts_vector() {
        // Setup SUT
        let scalar =
            Scalar::from_bytes_mod_order(hex_array("7cd0e075fa7955ba52c02759a6c90dbbfc10e6d40aea8d283e407d88cf538a05"));

        // Exercise
        let secret_point =
            scalar_mult_vfy(&scalar, &hex_array("2c3c6b8c4f3800e7aef6864025b4ed79bd599117e427c41bd47d93d654b4a51c"));

        // Verify
        assert_eq!(
            secret_point,
            Some(hex_array::<32>("7c13645fe790a468f62c39beb7388e541d8405d1ade69d1778c5fe3e7f6b600e"))
        );
    }

    #[test]
    fn scalar_mult_vfy_refuses_an_encoding_that_does_not_decode() {
        // Setup SUT
        let scalar =
            Scalar::from_bytes_mod_order(hex_array("7cd0e075fa7955ba52c02759a6c90dbbfc10e6d40aea8d283e407d88cf538a05"));

        // Exercise
        let secret_point =
            scalar_mult_vfy(&scalar, &hex_array("2b3c6b8c4f3800e7aef6864025b4ed79bd599117e427c41bd47d93d654b4a51c"));

        // Verify
        assert_eq!(secret_point, None);
    }

    #[test]
    fn scalar_mult_vfy_refuses_the_identity() {
        // Setup SUT
        let scalar =
            Scalar::from_bytes_mod_order(hex_array("7cd0e075fa7955ba52c02759a6c90dbbfc10e6d40aea8d283e407d88cf538a05"));

        // Exercise
        let secret_point = scalar_mult_vfy(&scalar, &[0; 32]);

        // Verify
        assert_eq!(secret_point, None);
    }

    #[test]
    fn a_sampled_scalar_is_below_2_to_the_252() {
        // Exercise
        let scalar = sample_scalar();

        // Verify
        assert!(scalar.to_bytes()[31] < 0x10);
    }
}
