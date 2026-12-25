//! Transport & direct-first policy enforcement.
//!
//! Direct P2P or LAN streams are permitted only when authenticated and (local OR
//! peer connected with signaling directory closed). Cloud relay is strictly
//! opt-in and fails closed unless `allow_relay` is explicitly enabled.

pub fn permitted(
    local: bool,
    authenticated: bool,
    peer_connected: bool,
    directory_off: bool,
    preview: bool,
    relay_used: bool,
    allow_relay: bool,
) -> bool {
    if !preview || !authenticated {
        return false;
    }
    if relay_used {
        return allow_relay;
    }
    local || (peer_connected && directory_off)
}

#[cfg(test)]
mod tests {
    use super::permitted;

    #[test]
    fn truth_table_all_128_combinations() {
        for mask in 0u8..128 {
            let local = (mask & 1) != 0;
            let auth = (mask & 2) != 0;
            let peer = (mask & 4) != 0;
            let dir_off = (mask & 8) != 0;
            let preview = (mask & 16) != 0;
            let relay_used = (mask & 32) != 0;
            let allow_relay = (mask & 64) != 0;

            let expected = if !preview || !auth {
                false
            } else if relay_used {
                allow_relay
            } else {
                local || (peer && dir_off)
            };

            assert_eq!(
                permitted(local, auth, peer, dir_off, preview, relay_used, allow_relay),
                expected,
                "mismatch for mask={mask}"
            );
        }
    }
}
