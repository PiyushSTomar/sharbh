#![forbid(unsafe_code)]

use proptest::prelude::*;
use srx_proto::{
    EXT_TAG_IDENTITY_CTX, ExtTlvEntry, IDENTITY_CTX_TLV_LEN, IdentityCtxTlv, decode_ext_tlv,
    encode_ext_tlv,
};

proptest! {
    #[test]
    fn identity_ctx_tlv_round_trips_arbitrary_fields(
        srx_id in any::<[u8; 32]>(),
        vault_epoch in any::<u64>(),
    ) {
        let ctx = IdentityCtxTlv {
            srx_id,
            vault_epoch,
        };
        let entry = ctx.to_tlv_entry();
        prop_assert_eq!(entry.tag, EXT_TAG_IDENTITY_CTX);
        prop_assert_eq!(entry.value.len(), IDENTITY_CTX_TLV_LEN);

        let encoded = encode_ext_tlv(&[entry]);
        prop_assert!(encoded.is_ok());
        if let Ok(wire) = encoded {
            let decoded = decode_ext_tlv(&wire, &[EXT_TAG_IDENTITY_CTX]);
            prop_assert!(decoded.is_ok());
            if let Ok(entries) = decoded {
                prop_assert_eq!(entries.len(), 1);
                let parsed = IdentityCtxTlv::from_tlv_entry(&entries[0]);
                prop_assert_eq!(parsed, Ok(ctx));
            }
        }
    }

    #[test]
    fn identity_ctx_tlv_rejects_wrong_lengths(len in 0usize..128) {
        prop_assume!(len != IDENTITY_CTX_TLV_LEN);
        let bad = ExtTlvEntry {
            tag: EXT_TAG_IDENTITY_CTX,
            flags: 0,
            value: vec![0xAAu8; len],
        };
        prop_assert!(IdentityCtxTlv::from_tlv_entry(&bad).is_err());
    }
}
