export type Settings = {
  output_dir: string | null;
  ffmpeg_path: string | null;
  auto_copy: boolean;
  context_menu: boolean;
};
export type Engines = {
  ffmpeg: boolean;
  ffprobe: boolean;
  qpdf: boolean;
  gs: boolean;
};
export type Cli = { paths: string[]; preset: string };
export type Probe = {
  path: string;
  kind: "video" | "image" | "pdf" | "unknown";
  bytes: number;
  duration_sec: number | null;
  width: number | null;
  height: number | null;
  warning: string | null;
  audio_bps: number | null;
};
export type Request = {
  path: string;
  preset: string;
  target_bytes?: number;
  format?: string;
  paths?: string[];
  force?: boolean;
  output_dir?: string;
};
export type JobEvent = {
  job_id: string;
  progress_pct?: number;
  message?: string;
  error_code?: string;
  output_path?: string;
  input_bytes?: number;
  output_bytes?: number;
  retried?: boolean;
};
export type Job = { id: string; file: Probe; request: Request };
