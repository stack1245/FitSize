import { useState, useEffect, useRef } from "react";
import { createRoot } from "react-dom/client";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { open } from "@tauri-apps/plugin-dialog";
import {
  FilePlus2,
  FolderOpen,
  Copy,
  X,
  GripVertical,
  ArrowUp,
  ArrowDown,
  Minimize2,
  Files,
  RotateCcw,
} from "lucide-react";
import { Button } from "./components/ui/button";
import { SettingsDialog } from "./components/SettingsDialog";
import { UpdateBanner, useUpdates } from "./components/Updates";
import type { Cli, Probe, Request, Job, JobEvent, Engines } from "./types";
import "./styles.css";

const presets: Record<string, string> = {
  discord_10mb: "10 MB",
  email_25mb: "25 MB",
  web_5mb: "5 MB",
  custom_mb: "직접 입력",
  image_format: "포맷 변환",
  pdf_compress: "PDF 압축",
  pdf_merge: "PDF 병합",
};
const goals: Record<string, number> = {
  discord_10mb: 10,
  email_25mb: 25,
  web_5mb: 5,
};
const labels: Record<string, string> = {
  discord_10mb: "디스코드",
  email_25mb: "메일",
  web_5mb: "웹",
};
function mb(n: number) {
  return (n / 1e6).toLocaleString("ko", { maximumFractionDigits: 6 }) + " MB";
}
function nameOf(path: string) {
  return path.split(/[\\/]/).pop();
}
function warning(f: Probe, target?: number) {
  if (f.kind === "video" && target && f.duration_sec && f.bytes > target) {
    const total = Math.floor((target * 7.6) / f.duration_sec);
    if (
      total - Math.min(f.audio_bps ?? 128000, 128000, Math.floor(total / 5)) <
      150000
    )
      return "화질이 매우 낮아질 수 있습니다.";
  }
  return f.duration_sec ? null : f.warning;
}
function App() {
  const updates = useUpdates();
  const [engines, detect] = useState<Engines>(),
    [files, setFiles] = useState<Probe[]>([]),
    [jobs, setJobs] = useState<Job[]>([]),
    [events, update] = useState<Record<string, JobEvent>>({});
  const [preset, select] = useState("discord_10mb"),
    [format, convert] = useState("webp"),
    [custom, input] = useState("10"),
    [notice, tell] = useState(""),
    [drag, highlight] = useState(false),
    [pending, wait] = useState(0),
    [ready, enable] = useState(false);
  const moving = useRef<string | null>(null);
  const merge = preset === "pdf_merge",
    target =
      preset === "custom_mb"
        ? Math.floor(Number(custom) * 1e6)
        : goals[preset] * 1e6 || undefined;
  const invalid =
    preset === "custom_mb" && !(target && target >= 100000 && target <= 5e9);
  async function run(fn: () => Promise<void>) {
    tell("");
    wait((n) => n + 1);
    try {
      await fn();
    } catch (e) {
      tell((e as Error)?.message || String(e));
    } finally {
      wait((n) => n - 1);
    }
  }
  async function refresh() {
    detect(await invoke<Engines>("detect_engines"));
  }
  async function submit(batch: Omit<Job, "id">[], remove: Probe[] = []) {
    const ids = await invoke<string[]>("start_jobs", {
      requests: batch.map((j) => j.request),
    });
    setJobs((old) => [...batch.map((j, i) => ({ ...j, id: ids[i] })), ...old]);
    setFiles((old) => old.filter((f) => !remove.includes(f)));
  }
  async function start(
    list: Probe[],
    mode: string,
    bytes?: number,
    fmt = "webp",
  ) {
    if (!list.length) return;
    if (mode.startsWith("pdf_") && list.some((f) => f.kind !== "pdf"))
      throw Error("PDF 파일만 남겨 주십시오.");
    if (mode === "image_format" && list.some((f) => f.kind !== "image"))
      throw Error("포맷 변환에는 이미지 파일만 사용할 수 있습니다.");
    if (list.some((f) => f.kind === "unknown"))
      throw Error("지원하지 않는 파일을 목록에서 제거하십시오.");
    const combining = mode === "pdf_merge";
    if (combining && list.length < 2)
      throw Error("PDF 파일을 두 개 이상 추가하십시오.");
    const batch = (combining ? [list[0]] : list).map((file) => ({
      file,
      request: {
        path: file.path,
        preset: mode,
        target_bytes: bytes,
        format: mode === "image_format" ? fmt : undefined,
        paths: combining ? list.map((f) => f.path) : undefined,
      } as Request,
    }));
    if (
      batch.some(
        (j) =>
          warning(j.file, bytes) &&
          j.file.kind === "video" &&
          bytes &&
          j.file.bytes > bytes,
      )
    ) {
      setConfirm({ batch, list });
      return;
    }
    await submit(batch, list);
  }
  const [confirm, setConfirm] = useState<{
    batch: Omit<Job, "id">[];
    list: Probe[];
  }>();
  async function add(paths: string[], mode?: string) {
    const list = await invoke<Probe[]>("inspect_files", { paths });
    setFiles((old) => [
      ...old,
      ...list.filter((f) => !old.some((o) => o.path === f.path)),
    ]);
    if (mode && Object.hasOwn(presets, mode) && mode !== "custom_mb")
      await start(list, mode, goals[mode] * 1e6 || undefined);
  }
  useEffect(() => {
    const cli = (c: Cli) => run(() => add(c.paths, c.preset));
    run(async () => {
      await Promise.all(
        ["job:progress", "job:completed", "job:failed"].map((topic) =>
          listen<JobEvent>(topic, ({ payload: p }) =>
            update((old) => ({ ...old, [p.job_id]: p })),
          ),
        ),
      );
      await listen<Cli>("cli:files", (e) => cli(e.payload));
      await getCurrentWebview().onDragDropEvent(({ payload: p }) => {
        highlight(p.type === "enter" || p.type === "over");
        if (p.type === "drop") run(() => add(p.paths));
      });
      enable(true);
      const initial = await invoke<Cli | null>("take_cli");
      for (const c of Array.isArray(initial)
        ? initial
        : initial
          ? [initial]
          : [])
        cli(c);
      await refresh();
    });
  }, []);
  function move(path: string, index: number) {
    setFiles((old) => {
      const next = [...old],
        i = next.findIndex((f) => f.path === path);
      if (i >= 0) next.splice(index, 0, ...next.splice(i, 1));
      return next;
    });
  }
  const video = engines?.ffmpeg && engines.ffprobe,
    pdf = engines?.qpdf || engines?.gs;
  return (
    <main className="flex flex-col h-dvh max-w-5xl mx-auto px-5 gap-3 py-3 min-h-96">
      <header className="flex items-center gap-2">
        <h1 className="flex items-center gap-2 font-bold text-xl tracking-tight mr-auto">
          <Minimize2 className="bg-primary text-background rounded-lg p-1 size-7" />
          FitSize
        </h1>
        {[
          ["FFmpeg", video],
          ["PDF", pdf],
        ].map(([label, ok]) => (
          <span
            key={String(label)}
            className="inline-flex gap-1.5 items-center rounded-full border px-2 py-1 text-xs"
          >
            <i
              className={
                "size-1.5 rounded-full " +
                (ok ? "bg-emerald-500" : "bg-amber-500")
              }
            />
            {label} {engines ? (ok ? "준비" : "미감지") : "확인 중"}
          </span>
        ))}
        <SettingsDialog engines={engines} refresh={refresh} updates={updates} />
      </header>
      <UpdateBanner
        updates={updates}
        busy={
          !!pending ||
          !!confirm ||
          jobs.some(
            ({ id }) => !events[id]?.output_path && !events[id]?.error_code,
          )
        }
      />
      {engines && (!video || !pdf) && (
        <small>
          {!video && "영상은 FFmpeg와 ffprobe가 필요합니다. "}
          {!pdf && "PDF는 qpdf 또는 Ghostscript가 필요합니다. "}설정에서 설치
          방법을 확인하십시오.
        </small>
      )}
      <button
        disabled={!ready}
        className={
          "flex items-center justify-center gap-4 border-2 border-dashed rounded-xl hover:bg-muted " +
          (drag ? "bg-muted border-primary " : "") +
          (files.length || jobs.length ? "h-20" : "h-36")
        }
        onClick={() =>
          run(async () => {
            const paths = await open({ multiple: true });
            if (paths) await add(paths);
          })
        }
      >
        <FilePlus2 size={28} strokeWidth={1.5} />
        <span className="text-left font-medium">
          {drag ? "여기에 놓으세요" : "파일을 끌어 놓거나 클릭하여 추가"}
          <small className="block mt-1 font-normal">
            동영상 · 이미지 · PDF
          </small>
        </span>
      </button>
      <div className="flex flex-wrap gap-1 bg-muted p-1 rounded-lg">
        {Object.entries(presets).map(([key, label]) => (
          <Button
            key={key}
            size="sm"
            variant="ghost"
            aria-pressed={preset === key}
            className={
              "flex-1 " +
              (preset === key
                ? "bg-background shadow-sm hover:bg-background"
                : "text-muted-foreground")
            }
            onClick={() => select(key)}
          >
            {label}
          </Button>
        ))}
      </div>
      <div className="flex flex-wrap items-center gap-2">
        {preset === "custom_mb" && (
          <label>
            <input
              className="w-24"
              type="number"
              min=".1"
              max="5000"
              step="any"
              value={custom}
              onChange={(e) => input(e.target.value)}
            />{" "}
            MB
          </label>
        )}
        {preset === "image_format" ? (
          <select
            aria-label="변환 포맷"
            value={format}
            onChange={(e) => convert(e.target.value)}
          >
            <option value="webp">WebP</option>
            <option value="jpg">JPG</option>
            <option value="png">PNG</option>
          </select>
        ) : (
          <small>
            {merge
              ? "손잡이를 끌어 병합 순서를 바꾸세요"
              : preset === "pdf_compress"
                ? "PDF 용량 자동 줄이기"
                : invalid
                  ? "0.1 ~ 5,000 MB 입력"
                  : (labels[preset]
                      ? labels[preset] + " · " + presets[preset] + " 이하 · "
                      : "") + "1 MB = 1,000,000 바이트"}
          </small>
        )}
        <Button
          className="ml-auto"
          disabled={
            updates.installing ||
            !files.length ||
            invalid ||
            !!pending ||
            !!confirm
          }
          onClick={() => run(() => start(files, preset, target, format))}
        >
          {files.length ? files.length + "개 " : ""}
          {merge ? "병합" : preset === "image_format" ? "변환" : "압축"} 시작
        </Button>
      </div>
      {confirm && (
        <div className="flex gap-2 items-center text-xs bg-muted p-2 rounded-lg">
          영상 화질이 매우 낮아질 수 있습니다.
          <Button
            size="sm"
            onClick={() =>
              run(async () => {
                await submit(
                  confirm.batch.map((j) => ({
                    ...j,
                    request: { ...j.request, force: true },
                  })),
                  confirm.list,
                );
                setConfirm(undefined);
              })
            }
            disabled={!!pending}
          >
            계속 실행
          </Button>
          <Button
            size="sm"
            variant="outline"
            onClick={() => setConfirm(undefined)}
          >
            취소
          </Button>
        </div>
      )}
      {notice && (
        <div role="status" className="text-xs break-all">
          {notice}
        </div>
      )}
      <section className="flex-1 min-h-28 overflow-auto border-t divide-y">
        {!files.length && !jobs.length && (
          <div className="flex flex-col gap-2 items-center justify-center h-full text-muted-foreground text-xs">
            <Files strokeWidth={1.4} />
            {pending ? "파일 확인 중…" : "추가한 파일이 여기에 표시됩니다"}
          </div>
        )}
        {files.map((f, i) => (
          <div
            key={f.path}
            data-index={i}
            className="flex items-center gap-2 py-2"
          >
            {merge && (
              <button
                className="touch-none cursor-grab"
                aria-label="순서 변경"
                onPointerDown={(e) => {
                  moving.current = f.path;
                  e.currentTarget.setPointerCapture(e.pointerId);
                }}
                onPointerMove={(e) => {
                  if (moving.current) {
                    const el = document
                      .elementFromPoint(e.clientX, e.clientY)
                      ?.closest<HTMLElement>("[data-index]");
                    if (el) move(moving.current, Number(el.dataset.index));
                  }
                }}
                onLostPointerCapture={() => (moving.current = null)}
              >
                <GripVertical size={16} />
              </button>
            )}
            <div className="flex-1 min-w-0">
              <div className="truncate font-medium" title={f.path}>
                {nameOf(f.path)}
              </div>
              <small>
                {mb(f.bytes)}{" "}
                {target && !invalid ? "→ " + mb(target) + " 이하" : ""}{" "}
                {f.width && f.height ? f.width + "×" + f.height : ""}{" "}
                {f.duration_sec ? Math.ceil(f.duration_sec) + "초" : ""}
              </small>
              {warning(f, target) && (
                <div className="text-xs text-amber-700 dark:text-amber-400">
                  {warning(f, target)}
                </div>
              )}
            </div>
            {merge && (
              <>
                <Button
                  title="위로"
                  size="icon"
                  variant="ghost"
                  disabled={!i}
                  onClick={() => move(f.path, i - 1)}
                >
                  <ArrowUp />
                </Button>
                <Button
                  title="아래로"
                  size="icon"
                  variant="ghost"
                  disabled={i === files.length - 1}
                  onClick={() => move(f.path, i + 1)}
                >
                  <ArrowDown />
                </Button>
              </>
            )}
            <Button
              title="목록에서 제거"
              size="icon"
              variant="ghost"
              onClick={() => setFiles((old) => old.filter((x) => x !== f))}
            >
              <X />
            </Button>
          </div>
        ))}
        {jobs.map(({ id, file, request }) => {
          const e = events[id],
            path = e?.output_path,
            bytes = e?.input_bytes ?? file.bytes,
            out = e?.output_bytes,
            pct = Math.round(e?.progress_pct ?? 0);
          return (
            <div key={id} className="flex items-center gap-2 py-3">
              <div className="min-w-0 flex-1">
                <div title={path || file.path} className="truncate font-medium">
                  {nameOf(path || file.path)}
                </div>
                <small>
                  {presets[request.preset]} · {mb(bytes)}{" "}
                  {out != null
                    ? "→ " +
                      mb(out) +
                      (bytes && bytes !== out
                        ? " · " +
                          Math.abs(100 - (out / bytes) * 100).toFixed(1) +
                          "% " +
                          (bytes > out ? "절감" : "증가")
                        : "")
                    : ""}{" "}
                  {e?.retried ? "자동 재시도" : ""}
                </small>
                {path ? (
                  <small>
                    {" "}
                    ·{" "}
                    {path === file.path ? "이미 목표 이하 · 원본 유지" : "완료"}
                  </small>
                ) : e?.error_code ? (
                  <p className="text-xs break-all text-red-600 dark:text-red-400">
                    {e.error_code === "cancelled" ? "취소됨" : e.message}
                  </p>
                ) : (
                  <>
                    <p className="text-xs">
                      {e?.message || "대기 중"} · {pct}%
                    </p>
                    <progress max="100" value={pct} />
                  </>
                )}
              </div>
              {path ? (
                <>
                  <Button
                    variant="outline"
                    size="icon"
                    title="결과 폴더 열기"
                    onClick={() =>
                      run(() => invoke("reveal_in_explorer", { path }))
                    }
                  >
                    <FolderOpen />
                  </Button>
                  <Button
                    variant="outline"
                    size="icon"
                    title="파일 복사"
                    onClick={() =>
                      run(async () => {
                        await invoke("copy_file_to_clipboard", { path });
                        tell("파일을 복사했습니다.");
                      })
                    }
                  >
                    <Copy />
                  </Button>
                </>
              ) : e?.error_code ? (
                <Button
                  variant="outline"
                  size="sm"
                  disabled={updates.installing || !!pending}
                  onClick={() => run(() => submit([{ file, request }]))}
                >
                  <RotateCcw />
                  재시도
                </Button>
              ) : (
                <Button
                  variant="outline"
                  size="sm"
                  onClick={() => run(() => invoke("cancel_job", { jobId: id }))}
                >
                  취소
                </Button>
              )}
            </div>
          );
        })}
      </section>
    </main>
  );
}
createRoot(document.getElementById("root")!).render(<App />);
