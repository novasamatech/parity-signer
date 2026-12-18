use std::convert::TryInto;
use std::fs;
use std::str::FromStr;

use crate::method::OlderMeta;
use crate::Error;
use crate::{
    decoding_with_proof::{decode_call, decode_extensions},
    parse_set,
    types::MetadataProof,
    MetadataBundle,
};
use defaults::default_types_vec;
use definitions::metadata::info_from_metadata;
use definitions::network_specs::ShortSpecs;
use frame_metadata::RuntimeMetadata;
use merkleized_metadata::types::Hash;
use parity_scale_codec::Decode;
use parity_scale_codec::Encode;
use pretty_assertions::assert_eq;
use sp_core::H256;

use subxt::{
    config::{
        extrinsic_params::{BaseExtrinsicParams, BaseExtrinsicParamsBuilder, Era, ExtrinsicParams},
        polkadot::PlainTip,
        PolkadotConfig,
    },
    utils::AccountId32,
};

fn metadata(filename: &str) -> RuntimeMetadata {
    let metadata_hex = std::fs::read_to_string(filename).unwrap();
    let metadata_vec = hex::decode(metadata_hex.trim()).unwrap()[4..].to_vec();
    RuntimeMetadata::decode(&mut &metadata_vec[..]).unwrap()
}

fn specs() -> ShortSpecs {
    ShortSpecs {
        base58prefix: 42,
        decimals: 12,
        genesis_hash: [
            225, 67, 242, 56, 3, 172, 80, 232, 246, 248, 230, 38, 149, 209, 206, 158, 78, 29, 104,
            170, 54, 193, 205, 44, 253, 21, 52, 2, 19, 243, 66, 62,
        ]
        .into(),
        name: "westend".to_string(),
        unit: "WND".to_string(),
    }
}

pub(crate) fn parse_and_display_set(
    data: &[u8],
    metadata: &RuntimeMetadata,
    short_specs: &ShortSpecs,
) -> Result<String, Error> {
    let meta_info = info_from_metadata(metadata)?;
    if meta_info.name != short_specs.name {
        return Err(Error::NetworkNameMismatch {
            name_metadata: meta_info.name,
            name_network_specs: short_specs.name.to_string(),
        });
    }
    let metadata_bundle = match metadata {
        RuntimeMetadata::V12(_) | RuntimeMetadata::V13(_) => {
            let older_meta = match metadata {
                RuntimeMetadata::V12(meta_v12) => OlderMeta::V12(meta_v12),
                RuntimeMetadata::V13(meta_v13) => OlderMeta::V13(meta_v13),
                _ => unreachable!(),
            };
            let types = match default_types_vec() {
                Ok(a) => {
                    if a.is_empty() {
                        return Err(Error::NoTypes);
                    }
                    a
                }
                Err(_) => return Err(Error::DefaultTypes),
            };
            MetadataBundle::Older {
                older_meta,
                types,
                network_version: meta_info.version,
            }
        }
        RuntimeMetadata::V14(meta_v14) => MetadataBundle::Sci {
            meta_v14,
            network_version: meta_info.version,
        },
        _ => unreachable!(), // just checked in the info_from_metadata function if the metadata is acceptable one
    };
    let (method_cards_result, extensions_cards, _, _) =
        parse_set(data, &metadata_bundle, short_specs, None)?;
    let mut method = String::new();
    let mut extensions = String::new();
    match method_cards_result {
        Ok(method_cards) => {
            for (i, x) in method_cards.iter().enumerate() {
                if i > 0 {
                    method.push_str(",\n");
                }
                method.push_str(&x.card.show_no_docs(x.indent));
            }
        }
        Err(e) => method = format!("{e}"),
    }
    for (i, x) in extensions_cards.iter().enumerate() {
        if i > 0 {
            extensions.push_str(",\n");
        }
        extensions.push_str(&x.card.show_no_docs(x.indent));
    }
    Ok(format!(
        "\nMethod:\n\n{method}\n\n\nExtensions:\n\n{extensions}"
    ))
}

#[subxt::subxt(runtime_metadata_path = "for_tests/westend9111.scale")]
mod westend9111 {}

#[subxt::subxt(runtime_metadata_path = "for_tests/westend9122.scale")]
mod westend9122 {}

#[subxt::subxt(runtime_metadata_path = "for_tests/acala2012.scale")]
mod acala2012 {}

#[subxt::subxt(runtime_metadata_path = "for_tests/moonbase1802.scale")]
mod moonbase1802 {}

// This struct is needed as a way to add a `Compact`
// length in front of the encoded method payload.
#[derive(parity_scale_codec::Encode)]
struct Method {
    method: Vec<u8>,
}

fn westend_genesis() -> H256 {
    H256::from_str("e143f23803ac50e8f6f8e62695d1ce9e4e1d68aa36c1cd2cfd15340213f3423e").unwrap()
}

fn moonbase_genesis() -> H256 {
    H256::from_str("91bc6e169807aaa54802737e1c504b2577d4fafedd5a02c10293b1cd60e39527").unwrap()
}

fn acala_genesis() -> H256 {
    H256::from_str("fc41b9bd8ef8fe53d58c7ea67c794c7ec9a73daf05e6d54b14ff6342c99ba64c").unwrap()
}

// Encode `Call` and `Extensions` into a payload that UOS compatible.
fn encode_call_and_params<I, H, C: Encode, P: ExtrinsicParams<I, H>>(
    call: &C,
    params: &P,
) -> Vec<u8> {
    let call = call.encode();

    let call = Method { method: call };

    let mut extensions = vec![];
    params.encode_extra_to(&mut extensions);
    params.encode_additional_to(&mut extensions);
    let mut tx = call.encode();

    tx.extend_from_slice(extensions.as_slice());

    tx
}

#[test]
fn tr_1() {
    use westend9111::runtime_types::{
        pallet_staking::{pallet::pallet::Call as StakingCall, RewardDestination},
        pallet_utility::pallet::Call as UtilityCall,
        westend_runtime::Call,
    };
    let mut calls = Vec::new();

    let staking_call_bond = StakingCall::bond {
        controller: AccountId32::from_str("5DfhGyQdFobKM8NsWvEeAKk5EQQgYe9AydgJ7rMB6E1EqRzV")
            .unwrap()
            .into(),
        value: 1061900000000,
        payee: RewardDestination::Staked,
    };
    calls.push(Call::Staking(staking_call_bond));

    let staking_call_nominate = StakingCall::nominate {
        targets: [
            "5CFPcUJgYgWryPaV1aYjSbTpbTLu42V32Ytw1L9rfoMAsfGh",
            "5G1ojzh47Yt8KoYhuAjXpHcazvsoCXe3G8LZchKDvumozJJJ",
            "5FZoQhgUCmqBxnkHX7jCqThScS2xQWiwiF61msg63CFL3Y8f",
        ]
        .iter()
        .map(|addr| AccountId32::from_str(addr).unwrap().into())
        .collect(),
    };

    let genesis_hash = westend_genesis();
    let block_hash =
        H256::from_str("5b1d91c89d3de85a4d6eee76ecf3a303cf38b59e7d81522eb7cd24b02eb161ff").unwrap();
    let params = BaseExtrinsicParams::<PolkadotConfig, PlainTip>::new(
        9111,
        7,
        2,
        genesis_hash,
        BaseExtrinsicParamsBuilder::new()
            .tip(PlainTip::new(0))
            .era(Era::Mortal(64, 5), block_hash),
    );

    calls.push(Call::Staking(staking_call_nominate));

    let batch = UtilityCall::batch_all { calls };
    let tx = Call::Utility(batch);

    let tx = encode_call_and_params(&tx, &params);
    let reply = parse_and_display_set(&tx, &metadata("for_tests/westend9111"), &specs()).unwrap();
    let reply_known = r#"
Method:

pallet: Utility,
  method: batch_all,
    field_name: calls,
      pallet: Staking,
        method: bond,
          field_name: controller,
            enum_variant_name: Id,
              Id: 5DfhGyQdFobKM8NsWvEeAKk5EQQgYe9AydgJ7rMB6E1EqRzV,
          field_name: value,
            balance: 1.061900000000 WND,
          field_name: payee,
            enum_variant_name: Staked,
      pallet: Staking,
        method: nominate,
          field_name: targets,
            enum_variant_name: Id,
              Id: 5CFPcUJgYgWryPaV1aYjSbTpbTLu42V32Ytw1L9rfoMAsfGh,
            enum_variant_name: Id,
              Id: 5G1ojzh47Yt8KoYhuAjXpHcazvsoCXe3G8LZchKDvumozJJJ,
            enum_variant_name: Id,
              Id: 5FZoQhgUCmqBxnkHX7jCqThScS2xQWiwiF61msg63CFL3Y8f


Extensions:

era: Mortal, phase: 5, period: 64,
nonce: 2,
tip: 0 pWND,
network: westend9111,
tx_version: 7,
block_hash: 5b1d91c89d3de85a4d6eee76ecf3a303cf38b59e7d81522eb7cd24b02eb161ff"#;
    assert_eq!(reply, reply_known,);
}

#[test]
fn tr_2() {
    use westend9111::runtime_types::{
        pallet_staking::{pallet::pallet::Call as StakingCall, RewardDestination},
        pallet_utility::pallet::Call as UtilityCall,
        westend_runtime::Call,
    };
    let mut calls = Vec::new();

    let staking_call_bond = StakingCall::bond {
        controller: AccountId32::from_str("5DfhGyQdFobKM8NsWvEeAKk5EQQgYe9AydgJ7rMB6E1EqRzV")
            .unwrap()
            .into(),
        value: 1061900000000,
        payee: RewardDestination::Staked,
    };
    calls.push(Call::Staking(staking_call_bond));

    let staking_call_nominate = StakingCall::nominate {
        targets: [
            "5CFPcUJgYgWryPaV1aYjSbTpbTLu42V32Ytw1L9rfoMAsfGh",
            "5G1ojzh47Yt8KoYhuAjXpHcazvsoCXe3G8LZchKDvumozJJJ",
            "5FZoQhgUCmqBxnkHX7jCqThScS2xQWiwiF61msg63CFL3Y8f",
        ]
        .iter()
        .map(|addr| AccountId32::from_str(addr).unwrap().into())
        .collect(),
    };

    let genesis_hash = westend_genesis();
    let block_hash =
        H256::from_str("5b1d91c89d3de85a4d6eee76ecf3a303cf38b59e7d81522eb7cd24b02eb161ff").unwrap();
    let params = BaseExtrinsicParams::<PolkadotConfig, PlainTip>::new(
        9111,
        7,
        2,
        genesis_hash,
        BaseExtrinsicParamsBuilder::new()
            .tip(PlainTip::new(0))
            .era(Era::Mortal(64, 5), block_hash),
    );

    calls.push(Call::Staking(staking_call_nominate));

    let batch = UtilityCall::batch_all { calls };

    let tx = Call::Utility(batch);

    let tx = encode_call_and_params(&tx, &params);
    let reply =
        parse_and_display_set(&tx, &metadata("for_tests/westend9120"), &specs()).unwrap_err();

    if let Error::WrongNetworkVersion {
        as_decoded,
        in_metadata,
    } = reply
    {
        assert_eq!(as_decoded, "9111".to_string());
        assert_eq!(in_metadata, 9120)
    } else {
        panic!("Expected Error::WrongNetworkVersion, got {:?}", reply);
    }
}

// Unable to use subxt, metadata v12.
#[test]
fn tr_3() {
    let data = hex::decode("a40403008eaf04151687736326c9fea17e25fc5287613693c912909cb226aa4794f26a480700e8764817b501b8003223000005000000e143f23803ac50e8f6f8e62695d1ce9e4e1d68aa36c1cd2cfd15340213f3423e538a7d7a0ac17eb6dd004578cb8e238c384a10f57c999a3fa1200409cd9b3f33").unwrap();
    let reply = parse_and_display_set(&data, &metadata("for_tests/westend9010"), &specs()).unwrap();
    let reply_known = "
Method:

pallet: Balances,
  method: transfer_keep_alive,
    varname: dest,
      enum_variant_name: Id,
        Id: 5FHneW46xGXgs5mUiveU4sbTyGBzmstUspZC92UhjJM694ty,
    varname: value,
      balance: 100.000000000 mWND


Extensions:

era: Mortal, phase: 27, period: 64,
nonce: 46,
tip: 0 pWND,
network: westend9010,
tx_version: 5,
block_hash: 538a7d7a0ac17eb6dd004578cb8e238c384a10f57c999a3fa1200409cd9b3f33";
    assert_eq!(reply, reply_known);
}

#[test]
fn tr_4() {
    use westend9111::runtime_types::{
        pallet_balances::pallet::Call as BalancesCall, westend_runtime::Call,
    };

    let dest = AccountId32::from_str("5FHneW46xGXgs5mUiveU4sbTyGBzmstUspZC92UhjJM694ty")
        .unwrap()
        .into();
    let genesis_hash = westend_genesis();
    let block_hash =
        H256::from_str("98a8ee9e389043cd8a9954b254d822d34138b9ae97d3b7f50dc6781b13df8d84").unwrap();
    let params = BaseExtrinsicParams::<PolkadotConfig, PlainTip>::new(
        9111,
        7,
        261,
        genesis_hash,
        BaseExtrinsicParamsBuilder::new()
            .tip(PlainTip::new(10_000_000))
            .era(Era::Mortal(64, 61), block_hash),
    );
    let call = BalancesCall::transfer_keep_alive {
        dest,
        value: 100_000_000,
    };

    let call = Call::Balances(call);

    let tx = encode_call_and_params(&call, &params);

    let reply = parse_and_display_set(&tx, &metadata("for_tests/westend9111"), &specs()).unwrap();
    let reply_known = "
Method:

pallet: Balances,
  method: transfer_keep_alive,
    field_name: dest,
      enum_variant_name: Id,
        Id: 5FHneW46xGXgs5mUiveU4sbTyGBzmstUspZC92UhjJM694ty,
    field_name: value,
      balance: 100.000000 uWND


Extensions:

era: Mortal, phase: 61, period: 64,
nonce: 261,
tip: 10.000000 uWND,
network: westend9111,
tx_version: 7,
block_hash: 98a8ee9e389043cd8a9954b254d822d34138b9ae97d3b7f50dc6781b13df8d84";
    assert_eq!(reply, reply_known);
}

#[test]
fn tr_5() {
    use westend9122::runtime_types::frame_system::pallet::Call as SystemCall;
    use westend9122::runtime_types::westend_runtime::Call;

    let remark =
"Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Congue eu consequat ac felis donec. Turpis egestas integer eget aliquet nibh praesent. Neque convallis a cras semper auctor neque. Netus et malesuada fames ac turpis egestas sed tempus. Pellentesque habitant morbi tristique senectus et netus et. Pretium vulputate sapien nec sagittis aliquam. Convallis aenean et tortor at risus viverra. Vivamus arcu felis bibendum ut tristique et egestas quis ipsum. Malesuada proin libero nunc consequat interdum varius. ".as_bytes().to_vec();

    let call = SystemCall::remark { remark };
    let call = Call::System(call);
    let genesis_hash = westend_genesis();
    let block_hash =
        H256::from_str("1b2b0a177ad4f3f93f9a56dae700e938a40201a5beabbda160a74c70e612c66a").unwrap();

    let params = BaseExtrinsicParams::<PolkadotConfig, PlainTip>::new(
        9122,
        7,
        11,
        genesis_hash,
        BaseExtrinsicParamsBuilder::new()
            .tip(PlainTip::new(0))
            .era(Era::Mortal(64, 36), block_hash),
    );

    let tx = encode_call_and_params(&call, &params);
    let reply = parse_and_display_set(&tx, &metadata("for_tests/westend9122"), &specs()).unwrap();
    let reply_known = "
Method:

pallet: System,
  method: remark,
    field_name: remark,
      text: Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Congue eu consequat ac felis donec. Turpis egestas integer eget aliquet nibh praesent. Neque convallis a cras semper auctor neque. Netus et malesuada fames ac turpis egestas sed tempus. Pellentesque habitant morbi tristique senectus et netus et. Pretium vulputate sapien nec sagittis aliquam. Convallis aenean et tortor at risus viverra. Vivamus arcu felis bibendum ut tristique et egestas quis ipsum. Malesuada proin libero nunc consequat interdum varius. 


Extensions:

era: Mortal, phase: 36, period: 64,
nonce: 11,
tip: 0 pWND,
network: westend9122,
tx_version: 7,
block_hash: 1b2b0a177ad4f3f93f9a56dae700e938a40201a5beabbda160a74c70e612c66a";

    assert_eq!(reply, reply_known);
}

#[test]
fn tr_6() {
    use acala2012::runtime_types::{
        acala_runtime::Call, pallet_balances::pallet::Call as BalancesCall,
    };

    let dest = AccountId32::from_str("25rZGFcFEWz1d81xB98PJN8LQu5cCwjyazAerGkng5NDuk9C")
        .unwrap()
        .into();

    let call = BalancesCall::transfer {
        dest,
        value: 100_000_000_000_000,
    };

    let call = Call::Balances(call);

    let genesis_hash = acala_genesis();
    let block_hash =
        H256::from_str("5cfeb3e46c080274613bdb80809a3e84fe782ac31ea91e2c778de996f738e620").unwrap();
    let params = BaseExtrinsicParams::<PolkadotConfig, PlainTip>::new(
        2012,
        1,
        0,
        genesis_hash,
        BaseExtrinsicParamsBuilder::new()
            .tip(PlainTip::new(0))
            .era(Era::Mortal(32, 18), block_hash),
    );

    let tx = encode_call_and_params(&call, &params);

    let specs_acala = ShortSpecs {
        base58prefix: 10,
        decimals: 12,
        genesis_hash,
        name: "acala".to_string(),
        unit: "ACA".to_string(),
    };
    let reply = parse_and_display_set(&tx, &metadata("for_tests/acala2012"), &specs_acala).unwrap();
    let reply_known = r#"
Method:

pallet: Balances,
  method: transfer,
    field_name: dest,
      enum_variant_name: Id,
        Id: 25rZGFcFEWz1d81xB98PJN8LQu5cCwjyazAerGkng5NDuk9C,
    field_name: value,
      balance: 100.000000000000 ACA


Extensions:

era: Mortal, phase: 18, period: 32,
nonce: 0,
tip: 0 pACA,
network: acala2012,
tx_version: 1,
block_hash: 5cfeb3e46c080274613bdb80809a3e84fe782ac31ea91e2c778de996f738e620"#;
    assert_eq!(reply, reply_known);
}

#[test]
fn tr_7() {
    use moonbase1802::runtime_types::{
        account::AccountId20, moonbase_runtime::Call, pallet_balances::pallet::Call as BalancesCall,
    };

    let dest = AccountId20(
        TryInto::<[u8; 20]>::try_into(
            hex::decode("e855f5e79ca68ecae0fe99a3fa46806461740e1a").unwrap(),
        )
        .unwrap(),
    );

    let call = BalancesCall::transfer {
        dest,
        value: 10_000_000_000_000_000,
    };
    let call = Call::Balances(call);

    let genesis_hash = moonbase_genesis();
    let block_hash =
        H256::from_str("2470dff6295dd9bb3e5a89c9eb7647d7c5ae525618d77757171718dc034be8f5").unwrap();
    let params = BaseExtrinsicParams::<PolkadotConfig, PlainTip>::new(
        1802,
        2,
        0,
        genesis_hash,
        BaseExtrinsicParamsBuilder::new()
            .tip(PlainTip::new(0))
            .era(Era::Mortal(32, 14), block_hash),
    );

    let tx = encode_call_and_params(&call, &params);

    let specs_moonbase = ShortSpecs {
        base58prefix: 1287,
        decimals: 18,
        genesis_hash,
        name: "moonbase".to_string(),
        unit: "DEV".to_string(),
    };

    let reply =
        parse_and_display_set(&tx, &metadata("for_tests/moonbase1802"), &specs_moonbase).unwrap();

    let reply_known = r#"
Method:

pallet: Balances,
  method: transfer,
    field_name: dest,
      Id: 0xe855f5e79ca68ecae0fe99a3fa46806461740e1a,
    field_name: value,
      balance: 10.000000000000000 mDEV


Extensions:

era: Mortal, phase: 14, period: 32,
nonce: 0,
tip: 0 aDEV,
network: moonbase1802,
tx_version: 2,
block_hash: 2470dff6295dd9bb3e5a89c9eb7647d7c5ae525618d77757171718dc034be8f5"#;

    assert_eq!(reply, reply_known)
}

#[test]
fn parse_raw_extrinsic_with_proof() {
    let proof_line = fs::read_to_string("for_tests/kusama_transfer_metadata_proof.txt").unwrap();
    let data = hex::decode(proof_line).unwrap();
    let metadata = MetadataProof::decode(&mut &data[..]).ok().unwrap();

    let call_data = hex::decode(
        "040000e2e058da1316f8425be6c6f7104bb44c96fa29ea8b890b4c2866ba8bb6bc67b807007c118d35",
    )
    .unwrap();

    let call_result = decode_call(&mut &call_data[..], &metadata);

    assert!(call_result.is_ok());

    let mut extension_data = hex::decode("00000001").unwrap();
    let mut included_in_signature_data = hex::decode("e0510f001a000000b0a8d493285c2df73290dfb7e61f870f17b41801197a149ca93654499ea3dafeb0a8d493285c2df73290dfb7e61f870f17b41801197a149ca93654499ea3dafe0170d7bc8f2b306a20914d9dac518ccfd7b08e1e0404e0379534327560d5391c38").unwrap();

    extension_data.append(&mut included_in_signature_data);

    let genesis_hash: Hash =
        hex::decode("b0a8d493285c2df73290dfb7e61f870f17b41801197a149ca93654499ea3dafe")
            .unwrap()
            .try_into()
            .expect("Slice must be exactly 32 bytes");

    let extension_result = decode_extensions(&mut &extension_data[..], &metadata, &genesis_hash);

    assert!(extension_result.is_ok());
}

#[test]
fn parse_extrinsic_with_malicious_array_type() {
    // This test verifies that malicious metadata with unreasonably large array sizes
    // is rejected early instead of causing a hang/DoS.
    let proof_line = "3000039881af39160330c2544f9e8fa1b204286e483878327a426e7a3302130345a3b897041c414832766f434e020a0338aec441041c6e365a583472320208fc0428567632577732685a486b031cd4a5ec160345819a4703580badc20004081511fdff04205a634a6b77534259031562cbde05f628dc28040449032fea48580803c62375ac00020b034b2daf9400021603d6dca56403256986630420736f6d344e46734204000330c2544f0428703459496d587242795500007a4f3c61041433e35904ebfc086774801e04e5d8e5d1df46ad98fe8f3c40870dc3f758738fa5835e1ee9831603a9e853fb169e8fa1b208080c51767a10031c4d5564427659771107600942012433627032564366766fb6a57a1c4a57616c674f690460";
    let data = hex::decode(proof_line).unwrap();

    let (metadata, call_data) = <(MetadataProof, Vec<u8>)>::decode(&mut &data[..])
        .ok()
        .unwrap();

    let call_result = decode_call(&mut &call_data[..], &metadata);

    // Invalid metadata with huge arrays should be rejected
    assert!(call_result.is_err());
}

#[test]
fn parse_extrinsic_with_unknown_type() {
    let data = fs::read("for_tests/malicios_extrinsic").unwrap();

    let (metadata, call_data) = <(MetadataProof, Vec<u8>)>::decode(&mut &data[..])
        .ok()
        .unwrap();

    let call_result = decode_call(&mut &call_data[..], &metadata);

    assert!(call_result.is_err());
}

#[test]
fn parse_extrinsic_with_malicious_sequence_length() {
    // This test verifies that malicious call data with a sequence claiming more items
    // than available bytes is rejected early instead of causing a hang/DoS.
    //
    // The hex data below contains:
    // - MetadataProof with a Sequence type (Vec<u8>) as the call type
    // - Call data claiming 1 million items but only providing 4 bytes
    //
    // Generated using generate_malicious_sequence_hex test (run with --ignored)
    let proof_line =
        "04000203000400000000000415160015000100000010746573742a000c1054455354200290d00300010203";
    let data = hex::decode(proof_line).unwrap();

    let (metadata, call_data) = <(MetadataProof, Vec<u8>)>::decode(&mut &data[..])
        .ok()
        .unwrap();

    let call_result = decode_call(&mut &call_data[..], &metadata);

    // Should be rejected because claimed length (1 million) exceeds available bytes (4)
    assert!(
        call_result.is_err(),
        "Malicious sequence with impossible length should be rejected"
    );
}

#[test]
fn parse_extrinsic_with_deeply_nested_calls() {
    // This test verifies that deeply nested call data (e.g., utility.batch containing
    // utility.batch containing ...) is rejected to prevent stack overflow.
    // See: https://github.com/novasamatech/parity-signer/issues/2542
    //
    // Generated using generate_nested_call_hex test (run with --ignored)
    // Contains 1000 levels of nested batch calls
    let data = fs::read("for_tests/deeply_nested_extrinsic").unwrap();

    let (metadata, call_data) = <(MetadataProof, Vec<u8>)>::decode(&mut &data[..])
        .ok()
        .unwrap();

    let call_result = decode_call(&mut &call_data[..], &metadata);

    // Should be rejected due to excessive recursion depth
    assert!(
        call_result.is_err(),
        "Deeply nested calls should be rejected to prevent stack overflow"
    );
}

/// Builds a minimal `MetadataProof` describing a single-pallet runtime whose
/// only call is `System::<method_name> { <field_name>: <field type> }`.
/// `field_types` are the leaves of the field type: the first one gets type id 2
/// and later ones ids 3, 4, ... so they can reference each other. Composite
/// leaves get the path `sp_core::AccountId32`, so they decode as accounts.
fn single_field_call_metadata_proof(
    method_name: &str,
    field_name: &str,
    field_type_name: &str,
    field_types: Vec<merkleized_metadata::types::TypeDef>,
) -> MetadataProof {
    use merkleized_metadata::types::{
        EnumerationVariant, ExtrinsicMetadata, Field, Type, TypeDef, TypeRef,
    };
    use merkleized_metadata::{ExtraInfo, Proof};

    let call_enum = Type {
        path: vec!["test_runtime".to_string(), "RuntimeCall".to_string()],
        type_def: TypeDef::Enumeration(EnumerationVariant {
            name: "System".to_string(),
            fields: vec![Field {
                name: None,
                ty: TypeRef::ById(1u32.into()),
                type_name: None,
            }],
            index: 0u32.into(),
        }),
        type_id: 0u32.into(),
    };

    let pallet_call_enum = Type {
        path: vec![
            "frame_system".to_string(),
            "pallet".to_string(),
            "Call".to_string(),
        ],
        type_def: TypeDef::Enumeration(EnumerationVariant {
            name: method_name.to_string(),
            fields: vec![Field {
                name: Some(field_name.to_string()),
                ty: TypeRef::ById(2u32.into()),
                type_name: Some(field_type_name.to_string()),
            }],
            index: 7u32.into(),
        }),
        type_id: 1u32.into(),
    };

    let mut leaves = vec![call_enum, pallet_call_enum];
    for (offset, type_def) in field_types.into_iter().enumerate() {
        let path = match &type_def {
            TypeDef::Composite(_) => vec!["sp_core".to_string(), "AccountId32".to_string()],
            _ => vec![],
        };
        leaves.push(Type {
            path,
            type_def,
            type_id: (2 + offset as u32).into(),
        });
    }
    let leaf_indices = (0..leaves.len() as u32).collect();

    MetadataProof {
        proof: Proof {
            leaves,
            leaf_indices,
            nodes: vec![],
        },
        extrinsic: ExtrinsicMetadata {
            version: 4,
            address_ty: TypeRef::Void,
            call_ty: TypeRef::ById(0u32.into()),
            signature_ty: TypeRef::Void,
            signed_extensions: vec![],
        },
        extra_info: ExtraInfo {
            spec_version: 1,
            spec_name: "test".to_string(),
            base58_prefix: 42,
            decimals: 12,
            token_symbol: "UNIT".to_string(),
        },
    }
}

fn byte_sequence_metadata_proof(method_name: &str, field_name: &str) -> MetadataProof {
    use merkleized_metadata::types::{TypeDef, TypeRef};

    single_field_call_metadata_proof(
        method_name,
        field_name,
        "Vec<u8>",
        vec![TypeDef::Sequence(TypeRef::U8)],
    )
}

fn byte_array_32() -> merkleized_metadata::types::TypeDef {
    use merkleized_metadata::types::{TypeDef, TypeDefArray, TypeRef};

    TypeDef::Array(TypeDefArray {
        len: 32,
        type_param: TypeRef::U8,
    })
}

fn encode_byte_sequence_call(payload: &[u8]) -> Vec<u8> {
    // pallet variant 0 (System), method variant 7, then SCALE-encoded Vec<u8>
    let mut call_data = vec![0u8, 7u8];
    call_data.extend(payload.to_vec().encode());
    call_data
}

fn collect_text_cards(cards: &[crate::decoding_commons::OutputCard]) -> Vec<String> {
    cards
        .iter()
        .filter_map(|c| match &c.card {
            crate::cards::ParserCard::Text(text) => Some(text.clone()),
            _ => None,
        })
        .collect()
}

fn collect_default_cards(cards: &[crate::decoding_commons::OutputCard]) -> Vec<String> {
    cards
        .iter()
        .filter_map(|c| match &c.card {
            crate::cards::ParserCard::Default(value) => Some(value.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn parse_remark_with_event_bytes_as_text() {
    let metadata = byte_sequence_metadata_proof("remark_with_event", "remark");
    let call_data = encode_byte_sequence_call(b"verify proxy ping");

    let cards = decode_call(&mut &call_data[..], &metadata).unwrap();

    assert_eq!(collect_text_cards(&cards), vec!["verify proxy ping"]);
    assert_eq!(
        collect_default_cards(&cards),
        Vec::<String>::new(),
        "remark bytes must not be rendered as per-byte cards"
    );
}

#[test]
fn parse_remark_with_invalid_utf8_as_hex() {
    let metadata = byte_sequence_metadata_proof("remark_with_event", "remark");
    let call_data = encode_byte_sequence_call(&[0xff, 0xfe, 0x00]);

    let cards = decode_call(&mut &call_data[..], &metadata).unwrap();

    assert_eq!(collect_text_cards(&cards), Vec::<String>::new());
    assert_eq!(collect_default_cards(&cards), vec!["0xfffe00"]);
}

fn remark_cards(remark: &[u8]) -> (Vec<String>, Vec<String>) {
    let metadata = byte_sequence_metadata_proof("remark_with_event", "remark");
    let call_data = encode_byte_sequence_call(remark);
    let cards = decode_call(&mut &call_data[..], &metadata).unwrap();
    (collect_text_cards(&cards), collect_default_cards(&cards))
}

#[test]
fn parse_remark_with_bidi_override_as_hex() {
    // U+202E RIGHT-TO-LEFT OVERRIDE would reverse what the user reads.
    let remark = "send to \u{202E}EVILADDR".as_bytes();

    let (text, default) = remark_cards(remark);

    assert_eq!(text, Vec::<String>::new());
    assert_eq!(default, vec![format!("0x{}", hex::encode(remark))]);
}

#[test]
fn parse_remark_with_line_break_as_hex() {
    // Line breaks could push a fake second line into the remark card.
    let remark = b"gm\n\nTransfer 0 DOT";

    let (text, default) = remark_cards(remark);

    assert_eq!(text, Vec::<String>::new());
    assert_eq!(default, vec![format!("0x{}", hex::encode(remark))]);
}

#[test]
fn parse_remark_with_zero_width_character_as_hex() {
    let remark = "to\u{200B}ken".as_bytes();

    let (text, default) = remark_cards(remark);

    assert_eq!(text, Vec::<String>::new());
    assert_eq!(default, vec![format!("0x{}", hex::encode(remark))]);
}

#[test]
fn parse_remark_with_markdown_link_kept_verbatim() {
    // The parser hands the text over unchanged; the apps render text cards
    // verbatim, so the hidden part of a Markdown link stays visible.
    let remark = r#"{"memo":"[gm](<","to":"ATTACKER","x":">)"}"#;

    let (text, default) = remark_cards(remark.as_bytes());

    assert_eq!(text, vec![remark]);
    assert_eq!(default, Vec::<String>::new());
}

#[test]
fn parse_remark_with_emoji_as_text() {
    // U+FE0F (emoji presentation selector) does not hide or reorder text.
    let remark = "gm \u{2764}\u{FE0F}";

    let (text, default) = remark_cards(remark.as_bytes());

    assert_eq!(text, vec![remark]);
    assert_eq!(default, Vec::<String>::new());
}

#[test]
fn parse_non_remark_byte_sequence_as_single_hex_card() {
    let metadata = byte_sequence_metadata_proof("set_code", "code");
    let call_data = encode_byte_sequence_call(&[0xde, 0xad, 0xbe, 0xef]);

    let cards = decode_call(&mut &call_data[..], &metadata).unwrap();

    assert_eq!(collect_text_cards(&cards), Vec::<String>::new());
    assert_eq!(collect_default_cards(&cards), vec!["0xdeadbeef"]);
}

#[test]
fn parse_byte_array_call_hash_as_single_hex_card() {
    // `multisig.approve_as_multi { call_hash: [u8; 32] }`: the hash must be
    // shown as one hex string the user can compare, not 32 decimal cards.
    let metadata = single_field_call_metadata_proof(
        "approve_as_multi",
        "call_hash",
        "[u8; 32]",
        vec![byte_array_32()],
    );
    let mut call_data = vec![0u8, 7u8];
    call_data.extend([0xab; 32]);

    let cards = decode_call(&mut &call_data[..], &metadata).unwrap();

    assert_eq!(
        collect_default_cards(&cards),
        vec![format!("0x{}", "ab".repeat(32))]
    );
}

#[test]
fn parse_byte_blobs_consume_exactly_their_bytes() {
    // The bytes are read from the undecoded input in one go; the decoder must
    // still move past exactly them, so what follows is read from the right place.
    let sequence = byte_sequence_metadata_proof("set_code", "code");
    let mut call_data = encode_byte_sequence_call(&[1, 2, 3]);
    call_data.extend([0xaa, 0xbb]);
    let mut input = &call_data[..];

    let cards = decode_call(&mut input, &sequence).unwrap();

    assert_eq!(collect_default_cards(&cards), vec!["0x010203"]);
    assert_eq!(input, [0xaa, 0xbb]);

    let array = single_field_call_metadata_proof(
        "approve_as_multi",
        "call_hash",
        "[u8; 32]",
        vec![byte_array_32()],
    );
    let mut call_data = vec![0u8, 7u8];
    call_data.extend([0xab; 32]);
    call_data.extend([0xaa, 0xbb]);
    let mut input = &call_data[..];

    decode_call(&mut input, &array).unwrap();

    assert_eq!(input, [0xaa, 0xbb]);
}

#[test]
fn parse_account_id_array_still_rendered_as_account() {
    // `AccountId32` wraps a `[u8; 32]`; the byte-blob path must leave it to
    // `AccountState` so it is still shown as an address.
    use merkleized_metadata::types::{Field, TypeDef, TypeRef};

    let account_id = TypeDef::Composite(vec![Field {
        name: None,
        ty: TypeRef::ById(3u32.into()),
        type_name: Some("[u8; 32]".to_string()),
    }]);
    let metadata = single_field_call_metadata_proof(
        "transfer",
        "dest",
        "AccountId32",
        vec![account_id, byte_array_32()],
    );
    let mut call_data = vec![0u8, 7u8];
    call_data.extend([0xab; 32]);

    let cards = decode_call(&mut &call_data[..], &metadata).unwrap();

    assert!(
        cards
            .iter()
            .any(|c| matches!(&c.card, crate::cards::ParserCard::Id { id, .. } if id.as_ref() == [0xab; 32])),
        "AccountId32 must be rendered as an account card"
    );
    assert_eq!(collect_default_cards(&cards), Vec::<String>::new());
}

fn westend9122_params() -> BaseExtrinsicParams<PolkadotConfig, PlainTip> {
    let block_hash =
        H256::from_str("1b2b0a177ad4f3f93f9a56dae700e938a40201a5beabbda160a74c70e612c66a").unwrap();
    BaseExtrinsicParams::<PolkadotConfig, PlainTip>::new(
        9122,
        7,
        11,
        westend_genesis(),
        BaseExtrinsicParamsBuilder::new()
            .tip(PlainTip::new(0))
            .era(Era::Mortal(64, 36), block_hash),
    )
}

const WESTEND9122_EXTENSIONS: &str = "era: Mortal, phase: 36, period: 64,
nonce: 11,
tip: 0 pWND,
network: westend9122,
tx_version: 7,
block_hash: 1b2b0a177ad4f3f93f9a56dae700e938a40201a5beabbda160a74c70e612c66a";

#[test]
fn legacy_multisig_call_hash_as_hex() {
    use westend9122::runtime_types::pallet_multisig::pallet::Call as MultisigCall;
    use westend9122::runtime_types::westend_runtime::Call;

    let call = Call::Multisig(MultisigCall::approve_as_multi {
        threshold: 2,
        other_signatories: vec![],
        maybe_timepoint: None,
        call_hash: [0xab; 32],
        max_weight: 1000,
    });
    let tx = encode_call_and_params(&call, &westend9122_params());
    let reply = parse_and_display_set(&tx, &metadata("for_tests/westend9122"), &specs()).unwrap();
    let reply_known = format!(
        "
Method:

pallet: Multisig,
  method: approve_as_multi,
    field_name: threshold,
      default: 2,
    field_name: other_signatories,
    field_name: maybe_timepoint,
      none: ,
    field_name: call_hash,
      default: 0x{},
    field_name: max_weight,
      default: 1000


Extensions:

{WESTEND9122_EXTENSIONS}",
        "ab".repeat(32)
    );

    assert_eq!(reply, reply_known);
}

fn legacy_set_code_reply(code: Vec<u8>) -> String {
    use westend9122::runtime_types::frame_system::pallet::Call as SystemCall;
    use westend9122::runtime_types::westend_runtime::Call;

    let call = Call::System(SystemCall::set_code { code });
    let tx = encode_call_and_params(&call, &westend9122_params());
    parse_and_display_set(&tx, &metadata("for_tests/westend9122"), &specs()).unwrap()
}

#[test]
fn legacy_empty_byte_sequence_as_empty_hex() {
    let reply = legacy_set_code_reply(vec![]);

    assert!(
        reply.contains("    field_name: code,\n      default: 0x\n"),
        "{}",
        reply
    );
}

#[test]
fn legacy_byte_sequence_as_hex() {
    use westend9122::runtime_types::frame_system::pallet::Call as SystemCall;
    use westend9122::runtime_types::westend_runtime::Call;

    let call = Call::System(SystemCall::set_code {
        code: vec![0xde, 0xad, 0xbe, 0xef],
    });
    let tx = encode_call_and_params(&call, &westend9122_params());
    let reply = parse_and_display_set(&tx, &metadata("for_tests/westend9122"), &specs()).unwrap();
    let reply_known = format!(
        "
Method:

pallet: System,
  method: set_code,
    field_name: code,
      default: 0xdeadbeef


Extensions:

{WESTEND9122_EXTENSIONS}"
    );

    assert_eq!(reply, reply_known);
}

fn legacy_remark_reply(remark: Vec<u8>) -> String {
    use westend9122::runtime_types::frame_system::pallet::Call as SystemCall;
    use westend9122::runtime_types::westend_runtime::Call;

    let call = Call::System(SystemCall::remark { remark });
    let tx = encode_call_and_params(&call, &westend9122_params());
    parse_and_display_set(&tx, &metadata("for_tests/westend9122"), &specs()).unwrap()
}

#[test]
fn legacy_remark_with_invalid_utf8_as_hex() {
    // Used to fail the whole transaction; now shown as hex, as in the
    // metadata-proof decoder.
    let reply = legacy_remark_reply(vec![0xff, 0xfe, 0x00]);

    assert!(
        reply.contains("    field_name: remark,\n      default: 0xfffe00\n"),
        "{}",
        reply
    );
}

#[test]
fn legacy_remark_with_bidi_override_as_hex() {
    let remark = "send to \u{202E}EVILADDR".as_bytes().to_vec();
    let reply = legacy_remark_reply(remark.clone());

    assert!(
        reply.contains(&format!(
            "    field_name: remark,\n      default: 0x{}\n",
            hex::encode(&remark)
        )),
        "{}",
        reply
    );
}

#[test]
fn legacy_remark_as_text() {
    let reply = legacy_remark_reply(b"verify proxy ping".to_vec());

    assert!(
        reply.contains("    field_name: remark,\n      text: verify proxy ping\n"),
        "{}",
        reply
    );
}

#[test]
fn parse_byte_sequence_with_length_above_u32_is_rejected() {
    // A `Vec<u8>` whose compact length does not fit in u32 must give a decoding
    // error, not an allocation sized by the attacker (panic or abort).
    let metadata = byte_sequence_metadata_proof("set_code", "code");
    let mut call_data = vec![0u8, 7u8];
    call_data.extend(parity_scale_codec::Compact(u64::MAX).encode());
    call_data.extend([0xde, 0xad]);

    assert!(decode_call(&mut &call_data[..], &metadata).is_err());
}

#[test]
fn parse_truncated_byte_array_is_rejected() {
    let metadata = single_field_call_metadata_proof(
        "approve_as_multi",
        "call_hash",
        "[u8; 32]",
        vec![byte_array_32()],
    );
    let mut call_data = vec![0u8, 7u8];
    call_data.extend([0xab; 31]);

    assert!(decode_call(&mut &call_data[..], &metadata).is_err());
}

#[test]
fn parse_empty_byte_sequence_as_empty_hex() {
    let metadata = byte_sequence_metadata_proof("set_code", "code");
    let call_data = encode_byte_sequence_call(&[]);

    let cards = decode_call(&mut &call_data[..], &metadata).unwrap();

    assert_eq!(collect_default_cards(&cards), vec!["0x"]);
}
