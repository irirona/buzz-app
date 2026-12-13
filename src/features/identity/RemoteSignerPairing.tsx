import { useCallback, useEffect, useState } from "react";
import { Button } from "../../shared/design-system/ui/Button";
import {
  connectOffer,
  pairBunker,
  type RemoteStatus,
  remoteStatus,
  unpair,
} from "./remote-signer";

/**
 * Desktop pairing for a remote NIP-46 signer. Purely additive surface: paste a
 * `bunker://` URI, or show a `nostrconnect://` offer for the signer to scan.
 * The local-key identity path is untouched; the host refuses a remote pairing
 * whenever a local key exists.
 */
export function RemoteSignerPairing() {
  const [status, setStatus] = useState<RemoteStatus | undefined>(undefined);
  const [uri, setUri] = useState("");
  const [offer, setOffer] = useState<string | undefined>(undefined);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | undefined>(undefined);

  useEffect(() => {
    let alive = true;
    remoteStatus()
      .then((next) => {
        if (alive) setStatus(next);
      })
      .catch((reason) => {
        if (alive) setError(String(reason));
      });
    return () => {
      alive = false;
    };
  }, []);

  const pair = useCallback(async () => {
    setBusy(true);
    setError(undefined);
    try {
      await pairBunker(uri.trim());
      setStatus(await remoteStatus());
      setUri("");
    } catch (reason) {
      setError(String(reason));
    } finally {
      setBusy(false);
    }
  }, [uri]);

  const showOffer = useCallback(async () => {
    setBusy(true);
    setError(undefined);
    try {
      const next = await connectOffer();
      setOffer(next.uri);
    } catch (reason) {
      setError(String(reason));
    } finally {
      setBusy(false);
    }
  }, []);

  const remove = useCallback(async () => {
    setBusy(true);
    setError(undefined);
    try {
      await unpair();
      setStatus(await remoteStatus());
    } catch (reason) {
      setError(String(reason));
    } finally {
      setBusy(false);
    }
  }, []);

  return (
    <div className="flex flex-col gap-2">
      <h2 className="text-heading text-standard">Remote signer</h2>
      {status && (
        <p className="text-body-sm text-subtle">
          {status.paired
            ? `Paired with ${status.peer.slice(0, 16)}…`
            : status.localKey
              ? "A local key is in use; pairing is unavailable."
              : "Not paired."}
        </p>
      )}
      {!status?.localKey && !status?.paired && (
        <div className="flex flex-col gap-2">
          <input
            value={uri}
            onChange={(event) => setUri(event.target.value)}
            placeholder="bunker://…"
            className="text-body"
            aria-label="Bunker URI"
          />
          <Button onClick={pair} disabled={busy || uri.trim().length === 0}>
            {busy ? "Pairing…" : "Pair with bunker URI"}
          </Button>
          <Button variant="ghost" onClick={showOffer} disabled={busy}>
            Show a nostrconnect offer instead
          </Button>
        </div>
      )}
      {offer && (
        <p className="break-all text-body-sm text-subtle">{offer}</p>
      )}
      {status?.paired && (
        <Button variant="ghost" onClick={remove} disabled={busy}>
          Unpair
        </Button>
      )}
      {error && <p className="text-body-sm text-error">{error}</p>}
    </div>
  );
}
