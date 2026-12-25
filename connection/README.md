# Tiandy callback test

## Outcome

The recorder registered on TCP 6400. The directory client counted one device, looked up the expected factory ID, and received an assigned proxy address on the same VPS. The SDK reported port 6399 on the two runs that recorded the exact assignment. No authenticated callback reached the viewer. No video was requested. All three tested listener ports were closed after the trials.

The directory and viewer ran as separate Linux x86-64 processes on one public IP. This tests the vendor callback path, not direct media to a separate device behind NAT. Nothing in the four inspected routines implements a complete two-peer NAT traversal negotiation. A proxy assignment does not itself establish a callback.

| Viewer listener | Viewer WAN port input | Directory WAN port input | Outcome |
|---|---|---|---|
| 6401 | 6401 | 6400 | Retry |
| 6401 | 6402 | 6400 | Retry |
| 6401 | 6401 | 6400, directory port set at startup | Retry |
| 6401 | 6401 | 6402 | Retry |
| 6399 | 6400 | 6400 | Retry |

Each login stopped after 30 status polls. Status 2 means retry. It does not identify the reason. The last three runs sampled established recorder sockets during the attempt. Only 6400 was observed. Polling can miss brief connections. The registered IP restriction excluded other peers. No public relay was used. The earlier single-process TCP result was a different test.

## Implementation

The included code reflects the final test. The test is deliberately one-shot. The receiver uses the vendor API for registration, directory lookup, proxy discovery and SERVER_REG_ACTIVE login. It does not log in through the returned proxy. The manager requires both successful SDK login and a socket from the expected recorder address on the viewer port before requesting the channel 1 substream. This is a diagnostic gate on a dedicated test machine, not proof of a relay-free path or a production authorization mechanism. No credentials, SDK binaries or video are included.

The decompiled listings are inferred pseudocode for NetSDK Linux x64 5.5.0.0. WanInfo stores the public port. Callback constructs its request with that value minus one. This does not tell us how the recorder interprets the field. RegistrationStatus returns the device count and also writes it through the output parameter. The explicit device lookup and assigned proxy queries follow Tiandy's Java sample.

## Reproduction on the prepared VPS

Run python3 test_manager.py for the offline gate checks. The live test uses the existing /opt/tiandy-test directory containing the matching SDK include and lib folders. Compile receiver.cpp there with c++ -std=c++17 -O1 -Iinclude receiver.cpp -Llib -lnvssdk -pthread -ldl -o receiver. The manager runs on the dedicated Ubuntu host under systemd and requires the previously verified recorder IP and factory ID in /run/tiandy-check/ip and /run/tiandy-check/id. These files are volatile. Supply the VPS IPv4 address as the only argument to manager.py and pipe the viewer username, viewer password, registration username and registration password as four newline-delimited lines through a protected SSH session. Keep credentials out of arguments, logs and archives. Exit 14 means the callback gate did not pass. The manager stops both transient units on exit.

For a genuine end-to-end trial, use a separate viewer with a reachable listener and verify both endpoints. For arbitrary mobile clients, a compatible recorder-side NAT traversal implementation remains necessary.
