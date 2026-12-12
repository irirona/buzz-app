//! Desktop pairing UI for a remote NIP-46 signer: paste a `bunker://` URI, or
//! show a `nostrconnect://` offer for the signer to scan. Purely additive —
//! nothing imports this yet; wiring it into the identity flow is a later,
//! product-side step. Status and pairing state come from the same host
//! commands the local-key flow uses, so the local path is untouched.

import { invoke } from "@tauri-apps/api/core";

export interface RemoteStatus {
  /** Whether a local key exists; when true the remote path is dormant. */
  localKey: boolean;
  /** Whether a remote signer pairing is saved. */
  paired: boolean;
  /** The paired signer's public key (hex), or "" when none. */
  peer: string;
  /** The default relays a new pairing would use. */
  relays: string[];
}

export interface PairResult {
  peer: string;
  relays?: string[];
}

export interface ConnectOfferResult {
  /** The managed offer's handle; pass it back to complete the pairing. */
  offerId: string;
  /** The nostrconnect:// URI for the signer to scan. */
  uri: string;
  relays: string[];
}

/** Parses a pasted URI without touching storage, so setup can preview it. */
export function parsePairingUri(uri: string): Promise<{
  mode: "bunker" | "nostrconnect";
  signer?: string | undefined;
  relays: string[];
}> {
  return invoke("identity_remote_parse_uri", { uri });
}

/** The host's pairing view: local key present? signer paired? which relays? */
export function remoteStatus(): Promise<RemoteStatus> {
  return invoke("identity_remote_status");
}

/** Pairs by scanning a bunker URI: handshake, get_public_key, save. */
export function pairBunker(uri: string): Promise<PairResult> {
  return invoke("identity_remote_pair_bunker", { uri });
}

/** Produces a `nostrconnect://` QR for our own signer to scan. */
export function connectOffer(relays?: string[]): Promise<ConnectOfferResult> {
  return invoke("identity_remote_connect_offer", { relays });
}

/** Completes the nostrconnect pairing after the signer accepted the offer. */
export function pairNostrconnect(
  offerId: string,
  relays: string[],
): Promise<PairResult> {
  return invoke("identity_remote_pair_nostrconnect", { offerId, relays });
}

/** Unpairs; any local-key identity is untouched. */
export function unpair(): Promise<void> {
  return invoke("identity_remote_unpair");
}
