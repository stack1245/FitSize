import { useCallback, useEffect, useRef, useState } from "react";
import { getVersion } from "@tauri-apps/api/app";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { Button } from "./ui/button";

type Release = { version: string; notes: string };
type Progress = { downloaded: number; total: number | null };
const key = "fitsize.autoCheckUpdates";

export function useUpdates() {
  const [automatic, setAutomatic] = useState(() => {
    try {
      return localStorage.getItem(key) !== "false";
    } catch {
      return true;
    }
  });
  const [current, setCurrent] = useState("");
  const [release, setRelease] = useState<Release | null>(null);
  const [message, setMessage] = useState("");
  const [checking, setChecking] = useState(false);
  const [installing, setInstalling] = useState(false);
  const [progress, setProgress] = useState<Progress>();
  const [error, setError] = useState("");
  const started = useRef(false);

  function saveAutomatic(value: boolean) {
    if (value === automatic) return;
    try {
      localStorage.setItem(key, String(value));
      setAutomatic(value);
    } catch {
      throw new Error("업데이트 확인 설정을 저장하지 못했습니다.");
    }
  }

  const check = useCallback(async (silent = false) => {
    setChecking(true);
    setMessage("");
    try {
      const next = await invoke<Release | null>("check_update");
      setRelease(next);
      setError("");
      if (next)
        setMessage(
          `설정 창을 닫으면 ${next.version} 업데이트를 설치할 수 있습니다.`,
        );
      else if (!silent) setMessage("최신 버전입니다.");
    } catch {
      if (!silent)
        setMessage(
          "업데이트를 확인하지 못했습니다. 연결을 확인하고 다시 시도하십시오.",
        );
    } finally {
      setChecking(false);
    }
  }, []);

  useEffect(() => {
    if (started.current) return;
    started.current = true;
    getVersion()
      .then(setCurrent)
      .catch(() => setCurrent("(버전 미확인)"));
    if (automatic) void check(true);
  }, [automatic, check]);

  async function install() {
    if (!release || installing || checking) return;
    setInstalling(true);
    setMessage("업데이트 설치 후 앱이 다시 시작됩니다.");
    setProgress(undefined);
    setError("");
    let stop;
    try {
      stop = await listen<Progress>("update-progress", ({ payload }) =>
        setProgress(payload),
      );
      await invoke("install_update", { version: release.version });
      setMessage("앱을 다시 시작합니다…");
    } catch {
      setInstalling(false);
      setMessage("");
      setError(
        "설치하지 못했습니다. 업데이트를 다시 확인하거나 잠시 후 재시도하십시오.",
      );
    } finally {
      stop?.();
    }
  }

  function dismiss() {
    setRelease(null);
    setMessage("");
  }

  return {
    automatic,
    saveAutomatic,
    current,
    release,
    checking,
    check,
    message,
    installing,
    install,
    progress,
    error,
    dismiss,
  };
}

export type Updates = ReturnType<typeof useUpdates>;

export function UpdateBanner({
  updates,
  busy,
}: {
  updates: Updates;
  busy: boolean;
}) {
  const { release, current, installing, progress, error, checking } = updates;
  if (!release) return null;
  const percent = progress?.total
    ? Math.min(100, Math.floor((progress.downloaded * 100) / progress.total))
    : undefined;
  return (
    <section
      aria-label="앱 업데이트"
      className="rounded-lg border p-3 text-sm space-y-2"
    >
      <div className="flex flex-wrap items-center gap-2">
        <strong className="mr-auto" role="status">
          FitSize {current} → {release.version}
        </strong>
        {!installing && (
          <>
            <Button
              size="sm"
              variant="ghost"
              disabled={checking}
              onClick={updates.dismiss}
            >
              나중에
            </Button>
            <Button
              size="sm"
              disabled={busy || checking}
              onClick={updates.install}
            >
              지금 업데이트
            </Button>
          </>
        )}
      </div>
      {installing ? (
        <div role="status">
          {progress && percent !== 100
            ? `다운로드 중 · ${percent === undefined ? (progress.downloaded / 1e6).toFixed(1) + " MB" : percent + "%"}`
            : updates.message}
          <progress aria-label="업데이트 다운로드" value={percent} max={100} />
        </div>
      ) : (
        <>
          {release.notes && (
            <p className="max-h-20 overflow-auto whitespace-pre-wrap break-words">
              {release.notes}
            </p>
          )}
          <small>
            {busy
              ? "파일 작업을 마친 후 설치할 수 있습니다."
              : "설치 후 앱이 자동으로 다시 시작됩니다."}
          </small>
          {error && (
            <p role="alert" className="text-red-600">
              {error}
            </p>
          )}
        </>
      )}
    </section>
  );
}
