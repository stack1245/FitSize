import { useState, useRef } from "react";
import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import { Settings2 } from "lucide-react";
import { Button } from "./ui/button";
import type { Updates } from "./Updates";
import type { Settings, Engines } from "../types";
export function SettingsDialog({
  engines,
  refresh,
  updates,
}: {
  updates: Updates;
  engines?: Engines;
  refresh: () => Promise<void>;
}) {
  const dialog = useRef<HTMLDialogElement>(null),
    [draft, set] = useState<Settings>(),
    [automatic, setAutomatic] = useState(updates.automatic),
    [error, fail] = useState(""),
    [busy, lock] = useState(false);
  async function run(fn: () => Promise<void>) {
    lock(true);
    fail("");
    try {
      await fn();
    } catch (e) {
      fail((e as Error)?.message || String(e));
    } finally {
      lock(false);
    }
  }
  return (
    <>
      <Button
        size="icon"
        variant="ghost"
        title="설정 및 엔진 설치 안내"
        onClick={() => {
          dialog.current?.showModal();
          setAutomatic(updates.automatic);
          set(undefined);
          run(async () => {
            set(await invoke<Settings>("get_settings"));
            await refresh();
          });
        }}
      >
        <Settings2 />
      </Button>
      <dialog
        ref={dialog}
        onCancel={(e) => {
          if (busy) e.preventDefault();
        }}
      >
        <h2 className="font-semibold text-lg mb-4">설정</h2>
        {draft && (
          <fieldset disabled={busy} className="space-y-4">
            {(["output_dir", "ffmpeg_path"] as const).map((k) => (
              <div key={k}>
                {k === "output_dir" ? "저장 폴더" : "FFmpeg 실행 파일"}
                <div className="flex gap-2 mt-1">
                  <input
                    className="min-w-0 flex-1"
                    aria-label={
                      k === "output_dir" ? "저장 폴더" : "FFmpeg 경로"
                    }
                    placeholder={
                      k === "output_dir" ? "원본과 같은 폴더" : "자동 감지"
                    }
                    value={draft[k] ?? ""}
                    onChange={(e) =>
                      set({ ...draft, [k]: e.target.value || null })
                    }
                  />
                  <Button
                    variant="outline"
                    size="sm"
                    onClick={() =>
                      run(async () => {
                        const path = await open({
                          directory: k === "output_dir",
                          multiple: false,
                        });
                        if (path) set({ ...draft, [k]: path });
                      })
                    }
                  >
                    찾기
                  </Button>
                </div>
              </div>
            ))}
            {(["auto_copy", "context_menu"] as const).map((k) =>
              k === "context_menu" &&
              !navigator.userAgent.includes("Windows") ? null : (
                <label key={k} className="flex gap-2">
                  <input
                    type="checkbox"
                    checked={draft[k]}
                    onChange={(e) => set({ ...draft, [k]: e.target.checked })}
                  />
                  {k === "auto_copy"
                    ? "완료한 파일을 클립보드에 자동 복사"
                    : "탐색기 우클릭 메뉴에 FitSize 표시"}
                </label>
              ),
            )}
            <section className="space-y-2 border-t pt-3">
              <div className="flex items-center justify-between">
                FitSize {updates.current}
                <Button
                  size="sm"
                  variant="outline"
                  disabled={updates.checking || updates.installing}
                  onClick={() => updates.check()}
                >
                  {updates.checking ? "확인 중…" : "업데이트 확인"}
                </Button>
              </div>
              <label className="flex gap-2">
                <input
                  type="checkbox"
                  checked={automatic}
                  onChange={(e) => setAutomatic(e.target.checked)}
                />
                자동 업데이트 확인 (앱 실행 시)
              </label>
              <small role="status">{updates.message}</small>
            </section>
            <div className="bg-muted p-3 rounded-lg text-xs leading-5">
              {engines &&
                Object.entries(engines).map(([key, v]) => (
                  <span className="mr-3 font-semibold" key={key}>
                    {key} {v ? "✓" : "미감지"}
                  </span>
                ))}
              <p>
                영상은 FFmpeg와 ffprobe를 같은 폴더에 설치하고 위에서 FFmpeg를
                선택하십시오. PDF는 qpdf 또는 Ghostscript를 설치한 뒤 실행
                폴더를 PATH에 추가하고 앱을 다시 시작하십시오.
              </p>
            </div>
          </fieldset>
        )}
        <p role="alert" className="text-red-600 break-all">
          {error}
        </p>
        <div className="flex justify-end gap-2 mt-4">
          <Button
            disabled={busy}
            variant="outline"
            onClick={() => dialog.current?.close()}
          >
            닫기
          </Button>
          <Button
            disabled={!draft || busy}
            onClick={() =>
              run(async () => {
                if (!draft) return;
                const prev = await invoke<Settings>("get_settings");
                if (prev.context_menu !== draft.context_menu)
                  await invoke("set_context_menu_enabled", {
                    enabled: draft.context_menu,
                  });
                await invoke("save_settings", { settings: draft });
                updates.saveAutomatic(automatic);
                await refresh();
                dialog.current?.close();
              })
            }
          >
            저장
          </Button>
        </div>
      </dialog>
    </>
  );
}
