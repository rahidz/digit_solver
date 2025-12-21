import { useEffect, useMemo, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import "./App.css";

type OpRequest = {
  add: boolean;
  sub: boolean;
  mul: boolean;
  div: boolean;
  pow: boolean;
  root: boolean;
};

type SolveRequest = {
  digits: string;
  min: number;
  max: number;
  concat: boolean;
  order: boolean;
  pow_zero_zero_is_one: boolean;
  sqrt_start_depth: number;
  sqrt_after_depth: number;
  fact_start_depth: number;
  fact_after_depth: number;
  double_fact_start: boolean;
  double_fact_after: boolean;
  sqr_start: boolean;
  sqr_after: boolean;
  cube_start: boolean;
  cube_after: boolean;
  cbrt_start: boolean;
  cbrt_after: boolean;
  inv_start: boolean;
  inv_after: boolean;
  pct_start: boolean;
  pct_after: boolean;
  subfact_start: boolean;
  subfact_after: boolean;
  gamma_start: boolean;
  gamma_after: boolean;
  dec_start: boolean;
  repeat_start_max_len: number;
  repeat_block_max_len: number;
  ops: OpRequest;
  keep_per_value: number;
  max_candidates_generated: number;
  max_states_visited: number;
  time_limit_ms: number;
};

type SolveLine = { n: number; expr: string | null };
type StatsResponse = {
  candidates_generated: number;
  candidates_kept: number;
  states_visited: number;
  seed_ms: number;
  combine_ms: number;
  prune_ms: number;
  elapsed_ms: number;
  stopped_early: boolean;
};
type SolveResponse = {
  results: SolveLine[];
  found: number;
  smallest_missing: number | null;
  stats: StatsResponse;
};

type SolveAllLine = { n: number; exprs: string[] };
type SolveAllResponse = {
  results: SolveAllLine[];
  found: number;
  smallest_missing: number | null;
  stats: StatsResponse;
};

type SolveBestProgressPayload = {
  run_id: number;
  cost_limit: number;
  done: boolean;
  cancelled: boolean;
  response: SolveResponse;
};

type Tab = "solve" | "settings";
type Mode = "best" | "all";
type ResultFilter = "all" | "found" | "missing";

const DEFAULT_DIGITS = ["1", "7", "8", "9"];
const DEFAULT_MIN = 0;
const DEFAULT_MAX = 200;
const DEFAULT_OPS: OpRequest = {
  add: true,
  sub: true,
  mul: true,
  div: true,
  pow: false,
  root: false,
};
const DEFAULT_POW_ZERO_ZERO_IS_ONE = false;
const DEFAULT_OUTPUT = "1-7-8-9#1.txt";
const DEFAULT_SQRT_START_DEPTH = 0;
const DEFAULT_SQRT_AFTER_DEPTH = 0;
const DEFAULT_FACT_START_DEPTH = 0;
const DEFAULT_FACT_AFTER_DEPTH = 0;
const DEFAULT_DOUBLE_FACT_START = false;
const DEFAULT_DOUBLE_FACT_AFTER = false;
const DEFAULT_SQR_START = false;
const DEFAULT_SQR_AFTER = false;
const DEFAULT_CUBE_START = false;
const DEFAULT_CUBE_AFTER = false;
const DEFAULT_CBRT_START = false;
const DEFAULT_CBRT_AFTER = false;
const DEFAULT_INV_START = false;
const DEFAULT_INV_AFTER = false;
const DEFAULT_PCT_START = false;
const DEFAULT_PCT_AFTER = false;
const DEFAULT_SUBFACT_START = false;
const DEFAULT_SUBFACT_AFTER = false;
const DEFAULT_GAMMA_START = false;
const DEFAULT_GAMMA_AFTER = false;
const DEFAULT_DEC_START = false;
const DEFAULT_REPEAT_START_MAX_LEN = 0;
const DEFAULT_REPEAT_BLOCK_MAX_LEN = 0;
const DEFAULT_SHOW_EXPR_COUNTS = false;
const DEFAULT_RESULT_FILTER: ResultFilter = "all";
const DEFAULT_CONTINUATION_LIST_ENABLED = true;
const DEFAULT_CONTINUATION_LIST_SIZE = 10;
const DEFAULT_MAX_CANDIDATES_GENERATED = 0;
const DEFAULT_MAX_STATES_VISITED = 0;
const DEFAULT_TIME_LIMIT_MS = 0;
const SOLVE_CACHE_VERSION = 1;

function digitsHyphenFromCsv(csv: string): string {
  return csv
    .split(",")
    .map((d) => d.trim())
    .filter(Boolean)
    .join("-");
}

function runCounterKey(digitsHyphen: string): string {
  return `telraam.runCounter.v1.${digitsHyphen}`;
}

function nextRunNumber(digitsHyphen: string): number {
  try {
    const key = runCounterKey(digitsHyphen);
    const raw = localStorage.getItem(key);
    const n = Number.parseInt(raw ?? "1", 10);
    const current = Number.isFinite(n) && n > 0 ? n : 1;
    localStorage.setItem(key, String(current + 1));
    return current;
  } catch {
    return 1;
  }
}

function defaultOutputPath(digitsHyphen: string, run: number): string {
  return `${digitsHyphen}#${run}.txt`;
}

function previewPathFromOutputPath(outputPath: string): string {
  const trimmed = outputPath.trim();
  if (!trimmed) return "";

  const runMatch = trimmed.match(/^(.*)#(\d+)\.txt$/);
  if (runMatch) return `${runMatch[1]}#PRE${runMatch[2]}.txt`;

  const txtMatch = trimmed.match(/^(.*)\.txt$/);
  if (txtMatch) return `${txtMatch[1]}#PRE.txt`;

  return `${trimmed}#PRE.txt`;
}

function safeParseJson<T>(raw: string | null): T | null {
  if (!raw) return null;
  try {
    return JSON.parse(raw) as T;
  } catch {
    return null;
  }
}

function safeInt(value: number, fallback: number): number {
  if (!Number.isFinite(value)) return fallback;
  return Math.trunc(value);
}

function hashString32(input: string): string {
  let h = 5381;
  for (let i = 0; i < input.length; i++) {
    h = ((h << 5) + h) ^ input.charCodeAt(i);
  }
  return (h >>> 0).toString(16);
}

function solveCacheKey(mode: Mode, request: SolveRequest): string {
  const json = JSON.stringify({ mode, request });
  const hash = hashString32(json);
  return `telraam.solveCache.v${SOLVE_CACHE_VERSION}.${hash}`;
}

type CachedSolveBest = {
  request: SolveRequest;
  response: SolveResponse;
  savedAtMs: number;
};

function isBudgeted(request: SolveRequest): boolean {
  return (
    request.max_candidates_generated > 0 ||
    request.max_states_visited > 0 ||
    request.time_limit_ms > 0
  );
}

function loadCachedBest(request: SolveRequest): SolveResponse | null {
  if (isBudgeted(request)) return null;
  const key = solveCacheKey("best", request);
  const cached = safeParseJson<CachedSolveBest>(localStorage.getItem(key));
  if (!cached) return null;
  if (JSON.stringify(cached.request) !== JSON.stringify(request)) return null;
  if (!cached.response || !cached.response.results) return null;
  return cached.response;
}

function saveCachedBest(request: SolveRequest, response: SolveResponse) {
  if (isBudgeted(request)) return;
  if (response.stats.stopped_early) return;
  const key = solveCacheKey("best", request);
  const payload: CachedSolveBest = {
    request,
    response,
    savedAtMs: Date.now(),
  };
  try {
    localStorage.setItem(key, JSON.stringify(payload));
  } catch {
    // Ignore quota / serialization issues.
  }
}

function findNewlyFoundBest(
  prev: SolveResponse | null,
  next: SolveResponse,
): { n: number; expr: string } | null {
  if (!prev || prev.results.length !== next.results.length) {
    for (const r of next.results) {
      if (r.expr) return { n: r.n, expr: r.expr };
    }
    return null;
  }

  let last: { n: number; expr: string } | null = null;
  for (let i = 0; i < next.results.length; i++) {
    const before = prev.results[i];
    const after = next.results[i];
    if (!before.expr && after.expr) {
      last = { n: after.n, expr: after.expr };
    }
  }
  return last;
}

function App() {
  const [tab, setTab] = useState<Tab>("solve");
  const [mode, setMode] = useState<Mode>("best");
  const [digits, setDigits] = useState<string[]>(DEFAULT_DIGITS);
  const [minTarget, setMinTarget] = useState<number>(DEFAULT_MIN);
  const [maxTarget, setMaxTarget] = useState<number>(DEFAULT_MAX);
  const [resultFilter, setResultFilter] = useState<ResultFilter>(DEFAULT_RESULT_FILTER);
  const [continuationListEnabled, setContinuationListEnabled] = useState<boolean>(
    DEFAULT_CONTINUATION_LIST_ENABLED,
  );
  const [continuationListSize, setContinuationListSize] = useState<number>(
    DEFAULT_CONTINUATION_LIST_SIZE,
  );

  const [concat, setConcat] = useState<boolean>(true);
  const [order, setOrder] = useState<boolean>(false);
  const [ops, setOps] = useState<OpRequest>(DEFAULT_OPS);
  const [powZeroZeroIsOne, setPowZeroZeroIsOne] = useState<boolean>(
    DEFAULT_POW_ZERO_ZERO_IS_ONE,
  );
  const [sqrtStartDepth, setSqrtStartDepth] = useState<number>(DEFAULT_SQRT_START_DEPTH);
  const [sqrtAfterDepth, setSqrtAfterDepth] = useState<number>(DEFAULT_SQRT_AFTER_DEPTH);
  const [factStartDepth, setFactStartDepth] = useState<number>(DEFAULT_FACT_START_DEPTH);
  const [factAfterDepth, setFactAfterDepth] = useState<number>(DEFAULT_FACT_AFTER_DEPTH);
  const [doubleFactStart, setDoubleFactStart] = useState<boolean>(DEFAULT_DOUBLE_FACT_START);
  const [doubleFactAfter, setDoubleFactAfter] = useState<boolean>(DEFAULT_DOUBLE_FACT_AFTER);
  const [sqrStart, setSqrStart] = useState<boolean>(DEFAULT_SQR_START);
  const [sqrAfter, setSqrAfter] = useState<boolean>(DEFAULT_SQR_AFTER);
  const [cubeStart, setCubeStart] = useState<boolean>(DEFAULT_CUBE_START);
  const [cubeAfter, setCubeAfter] = useState<boolean>(DEFAULT_CUBE_AFTER);
  const [cbrtStart, setCbrtStart] = useState<boolean>(DEFAULT_CBRT_START);
  const [cbrtAfter, setCbrtAfter] = useState<boolean>(DEFAULT_CBRT_AFTER);
  const [invStart, setInvStart] = useState<boolean>(DEFAULT_INV_START);
  const [invAfter, setInvAfter] = useState<boolean>(DEFAULT_INV_AFTER);
  const [pctStart, setPctStart] = useState<boolean>(DEFAULT_PCT_START);
  const [pctAfter, setPctAfter] = useState<boolean>(DEFAULT_PCT_AFTER);
  const [subfactStart, setSubfactStart] = useState<boolean>(DEFAULT_SUBFACT_START);
  const [subfactAfter, setSubfactAfter] = useState<boolean>(DEFAULT_SUBFACT_AFTER);
  const [gammaStart, setGammaStart] = useState<boolean>(DEFAULT_GAMMA_START);
  const [gammaAfter, setGammaAfter] = useState<boolean>(DEFAULT_GAMMA_AFTER);
  const [decStart, setDecStart] = useState<boolean>(DEFAULT_DEC_START);
  const [repeatStartMaxLen, setRepeatStartMaxLen] = useState<number>(DEFAULT_REPEAT_START_MAX_LEN);
  const [repeatBlockMaxLen, setRepeatBlockMaxLen] = useState<number>(DEFAULT_REPEAT_BLOCK_MAX_LEN);
  const [keepPerValue, setKeepPerValue] = useState<number>(6);
  const [maxCandidatesGenerated, setMaxCandidatesGenerated] = useState<number>(
    DEFAULT_MAX_CANDIDATES_GENERATED,
  );
  const [maxStatesVisited, setMaxStatesVisited] = useState<number>(DEFAULT_MAX_STATES_VISITED);
  const [timeLimitMs, setTimeLimitMs] = useState<number>(DEFAULT_TIME_LIMIT_MS);
  const [outputPath, setOutputPath] = useState<string>(DEFAULT_OUTPUT);
  const [outputPathDirty, setOutputPathDirty] = useState<boolean>(false);
  const [showExprCounts, setShowExprCounts] = useState<boolean>(DEFAULT_SHOW_EXPR_COUNTS);

  const [isRunning, setIsRunning] = useState<boolean>(false);
  const [isSaving, setIsSaving] = useState<boolean>(false);
  const [error, setError] = useState<string | null>(null);
  const [log, setLog] = useState<string[]>([]);
  const [responseBest, setResponseBest] = useState<SolveResponse | null>(null);
  const [responseAll, setResponseAll] = useState<SolveAllResponse | null>(null);
  const [selectedN, setSelectedN] = useState<number | null>(null);
  const bestRunIdRef = useRef<number>(0);
  const lastBestResponseRef = useRef<SolveResponse | null>(null);
  const bestRunRequestRef = useRef<SolveRequest | null>(null);
  const [cancelRequested, setCancelRequested] = useState<boolean>(false);
  const [bestCostLimit, setBestCostLimit] = useState<number | null>(null);
  const [lastFound, setLastFound] = useState<{ n: number; expr: string } | null>(null);

  const digitsString = useMemo(() => {
    const cleaned = digits.map((d) => d.trim()).filter((d) => d.length > 0);
    return cleaned.join(",");
  }, [digits]);

  useEffect(() => {
    const saved = safeParseJson<{
      mode: Mode;
      digits: string[];
      minTarget: number;
      maxTarget: number;
      concat: boolean;
      order: boolean;
      sqrtStartDepth: number;
      sqrtAfterDepth: number;
      factStartDepth: number;
      factAfterDepth: number;
      doubleFactStart: boolean;
      doubleFactAfter: boolean;
      sqrStart: boolean;
      sqrAfter: boolean;
      cubeStart: boolean;
      cubeAfter: boolean;
      cbrtStart: boolean;
      cbrtAfter: boolean;
      invStart: boolean;
      invAfter: boolean;
      pctStart: boolean;
      pctAfter: boolean;
      subfactStart: boolean;
      subfactAfter: boolean;
      gammaStart: boolean;
      gammaAfter: boolean;
      decStart: boolean;
      repeatStartMaxLen: number;
      repeatBlockMaxLen: number;
      ops: OpRequest;
      powZeroZeroIsOne: boolean;
      keepPerValue: number;
      maxCandidatesGenerated: number;
      maxStatesVisited: number;
      timeLimitMs: number;
      outputPath: string;
      outputPathDirty: boolean;
      showExprCounts: boolean;
      resultFilter: ResultFilter;
      continuationListEnabled: boolean;
      continuationListSize: number;
    }>(localStorage.getItem("telraam.settings.v1"));

    if (saved) {
      if (saved.mode === "best" || saved.mode === "all") setMode(saved.mode);
      if (Array.isArray(saved.digits)) setDigits(saved.digits);
      if (typeof saved.minTarget === "number") setMinTarget(saved.minTarget);
      if (typeof saved.maxTarget === "number") setMaxTarget(saved.maxTarget);
      if (typeof saved.concat === "boolean") setConcat(saved.concat);
      if (typeof saved.order === "boolean") setOrder(saved.order);
      if (typeof saved.sqrtStartDepth === "number") setSqrtStartDepth(saved.sqrtStartDepth);
      if (typeof saved.sqrtAfterDepth === "number") setSqrtAfterDepth(saved.sqrtAfterDepth);
      if (typeof saved.factStartDepth === "number") setFactStartDepth(saved.factStartDepth);
      if (typeof saved.factAfterDepth === "number") setFactAfterDepth(saved.factAfterDepth);
      if (typeof saved.doubleFactStart === "boolean") setDoubleFactStart(saved.doubleFactStart);
      if (typeof saved.doubleFactAfter === "boolean") setDoubleFactAfter(saved.doubleFactAfter);
      if (typeof saved.sqrStart === "boolean") setSqrStart(saved.sqrStart);
      if (typeof saved.sqrAfter === "boolean") setSqrAfter(saved.sqrAfter);
      if (typeof saved.cubeStart === "boolean") setCubeStart(saved.cubeStart);
      if (typeof saved.cubeAfter === "boolean") setCubeAfter(saved.cubeAfter);
      if (typeof saved.cbrtStart === "boolean") setCbrtStart(saved.cbrtStart);
      if (typeof saved.cbrtAfter === "boolean") setCbrtAfter(saved.cbrtAfter);
      if (typeof saved.invStart === "boolean") setInvStart(saved.invStart);
      if (typeof saved.invAfter === "boolean") setInvAfter(saved.invAfter);
      if (typeof saved.pctStart === "boolean") setPctStart(saved.pctStart);
      if (typeof saved.pctAfter === "boolean") setPctAfter(saved.pctAfter);
      if (typeof saved.subfactStart === "boolean") setSubfactStart(saved.subfactStart);
      if (typeof saved.subfactAfter === "boolean") setSubfactAfter(saved.subfactAfter);
      if (typeof saved.gammaStart === "boolean") setGammaStart(saved.gammaStart);
      if (typeof saved.gammaAfter === "boolean") setGammaAfter(saved.gammaAfter);
      if (typeof saved.decStart === "boolean") setDecStart(saved.decStart);
      if (typeof saved.repeatStartMaxLen === "number") setRepeatStartMaxLen(saved.repeatStartMaxLen);
      if (typeof saved.repeatBlockMaxLen === "number") setRepeatBlockMaxLen(saved.repeatBlockMaxLen);
      if (saved.ops) {
        setOps({
          add: !!saved.ops.add,
          sub: !!saved.ops.sub,
          mul: !!saved.ops.mul,
          div: !!saved.ops.div,
          pow: !!saved.ops.pow,
          root: !!saved.ops.root,
        });
      }
      if (typeof saved.powZeroZeroIsOne === "boolean") {
        setPowZeroZeroIsOne(saved.powZeroZeroIsOne);
      }
      if (typeof saved.keepPerValue === "number") setKeepPerValue(saved.keepPerValue);
      if (typeof saved.maxCandidatesGenerated === "number") {
        setMaxCandidatesGenerated(saved.maxCandidatesGenerated);
      }
      if (typeof saved.maxStatesVisited === "number") setMaxStatesVisited(saved.maxStatesVisited);
      if (typeof saved.timeLimitMs === "number") setTimeLimitMs(saved.timeLimitMs);
      if (typeof saved.outputPath === "string") setOutputPath(saved.outputPath);
      if (typeof saved.outputPathDirty === "boolean") {
        setOutputPathDirty(saved.outputPathDirty);
      } else if (typeof saved.outputPath === "string") {
        setOutputPathDirty(true);
      }
      if (typeof saved.showExprCounts === "boolean") setShowExprCounts(saved.showExprCounts);
      if (
        saved.resultFilter === "all" ||
        saved.resultFilter === "found" ||
        saved.resultFilter === "missing"
      ) {
        setResultFilter(saved.resultFilter);
      }
      if (typeof saved.continuationListEnabled === "boolean") {
        setContinuationListEnabled(saved.continuationListEnabled);
      }
      if (typeof saved.continuationListSize === "number") {
        setContinuationListSize(saved.continuationListSize);
      }
    }
  }, []);

  useEffect(() => {
    let unlistenProgress: (() => void) | null = null;
    let unlistenDone: (() => void) | null = null;

    (async () => {
      unlistenProgress = await listen<SolveBestProgressPayload>(
        "solve_best_progress",
        (event) => {
          if (event.payload.run_id !== bestRunIdRef.current) return;
          const prev = lastBestResponseRef.current;
          const next = event.payload.response;
          lastBestResponseRef.current = next;
          setBestCostLimit(event.payload.cost_limit);
          setResponseBest(next);

          const newlyFound = findNewlyFoundBest(prev, next);
          if (newlyFound) setLastFound(newlyFound);

          setLog((prev) => [
            ...prev,
            `Progress: cost<=${event.payload.cost_limit} found=${event.payload.response.found}`,
          ]);
        },
      );

      unlistenDone = await listen<SolveBestProgressPayload>("solve_best_done", (event) => {
        if (event.payload.run_id !== bestRunIdRef.current) return;
        const prev = lastBestResponseRef.current;
        const next = event.payload.response;
        lastBestResponseRef.current = next;
        setBestCostLimit(event.payload.cost_limit);
        setResponseBest(next);

        const newlyFound = findNewlyFoundBest(prev, next);
        if (newlyFound) setLastFound(newlyFound);
        setIsRunning(false);
        setCancelRequested(false);

        setLog((prev) => [
          ...prev,
          event.payload.cancelled
            ? `Solve cancelled. Found=${event.payload.response.found}.`
            : `Solve finished. Found=${event.payload.response.found}.`,
        ]);

        if (!event.payload.cancelled) {
          const req = bestRunRequestRef.current;
          if (req) saveCachedBest(req, next);
        }
      });
    })();

    return () => {
      if (unlistenProgress) unlistenProgress();
      if (unlistenDone) unlistenDone();
    };
  }, []);

  useEffect(() => {
    localStorage.setItem(
      "telraam.settings.v1",
      JSON.stringify({
        mode,
        digits,
        minTarget,
        maxTarget,
        concat,
        order,
        sqrtStartDepth,
        sqrtAfterDepth,
        factStartDepth,
        factAfterDepth,
        doubleFactStart,
        doubleFactAfter,
        sqrStart,
        sqrAfter,
        cubeStart,
        cubeAfter,
        cbrtStart,
        cbrtAfter,
        invStart,
        invAfter,
        pctStart,
        pctAfter,
        subfactStart,
        subfactAfter,
        gammaStart,
        gammaAfter,
        decStart,
        repeatStartMaxLen,
        repeatBlockMaxLen,
        ops,
        powZeroZeroIsOne,
        keepPerValue,
        maxCandidatesGenerated,
        maxStatesVisited,
        timeLimitMs,
        outputPath,
        outputPathDirty,
        showExprCounts,
        resultFilter,
        continuationListEnabled,
        continuationListSize,
      }),
    );
  }, [
    mode,
    digits,
    minTarget,
    maxTarget,
    resultFilter,
    continuationListEnabled,
    continuationListSize,
    concat,
    order,
    sqrtStartDepth,
    sqrtAfterDepth,
    factStartDepth,
    factAfterDepth,
    doubleFactStart,
    doubleFactAfter,
    sqrStart,
    sqrAfter,
    cubeStart,
    cubeAfter,
    cbrtStart,
    cbrtAfter,
    invStart,
    invAfter,
    pctStart,
    pctAfter,
    subfactStart,
    subfactAfter,
    gammaStart,
    gammaAfter,
    decStart,
    repeatStartMaxLen,
    repeatBlockMaxLen,
    ops,
    powZeroZeroIsOne,
    keepPerValue,
    maxCandidatesGenerated,
    maxStatesVisited,
    timeLimitMs,
    outputPath,
    outputPathDirty,
    showExprCounts,
  ]);

  function updateDigit(index: number, value: string) {
    const next = [...digits];
    const trimmed = value.trim();
    if (trimmed === "") {
      next[index] = "";
      setDigits(next);
      return;
    }
    if (!/^\d$/.test(trimmed)) return;
    next[index] = trimmed;
    setDigits(next);
  }

  function resetDefaults() {
    setMode("best");
    setDigits(DEFAULT_DIGITS);
    setMinTarget(DEFAULT_MIN);
    setMaxTarget(DEFAULT_MAX);
    setResultFilter(DEFAULT_RESULT_FILTER);
    setContinuationListEnabled(DEFAULT_CONTINUATION_LIST_ENABLED);
    setContinuationListSize(DEFAULT_CONTINUATION_LIST_SIZE);
    setConcat(true);
    setOrder(false);
    setOps(DEFAULT_OPS);
    setPowZeroZeroIsOne(DEFAULT_POW_ZERO_ZERO_IS_ONE);
    setSqrtStartDepth(DEFAULT_SQRT_START_DEPTH);
    setSqrtAfterDepth(DEFAULT_SQRT_AFTER_DEPTH);
    setFactStartDepth(DEFAULT_FACT_START_DEPTH);
    setFactAfterDepth(DEFAULT_FACT_AFTER_DEPTH);
    setDoubleFactStart(DEFAULT_DOUBLE_FACT_START);
    setDoubleFactAfter(DEFAULT_DOUBLE_FACT_AFTER);
    setSqrStart(DEFAULT_SQR_START);
    setSqrAfter(DEFAULT_SQR_AFTER);
    setCubeStart(DEFAULT_CUBE_START);
    setCubeAfter(DEFAULT_CUBE_AFTER);
    setCbrtStart(DEFAULT_CBRT_START);
    setCbrtAfter(DEFAULT_CBRT_AFTER);
    setInvStart(DEFAULT_INV_START);
    setInvAfter(DEFAULT_INV_AFTER);
    setPctStart(DEFAULT_PCT_START);
    setPctAfter(DEFAULT_PCT_AFTER);
    setSubfactStart(DEFAULT_SUBFACT_START);
    setSubfactAfter(DEFAULT_SUBFACT_AFTER);
    setGammaStart(DEFAULT_GAMMA_START);
    setGammaAfter(DEFAULT_GAMMA_AFTER);
    setDecStart(DEFAULT_DEC_START);
    setRepeatStartMaxLen(DEFAULT_REPEAT_START_MAX_LEN);
    setRepeatBlockMaxLen(DEFAULT_REPEAT_BLOCK_MAX_LEN);
    setKeepPerValue(6);
    setMaxCandidatesGenerated(DEFAULT_MAX_CANDIDATES_GENERATED);
    setMaxStatesVisited(DEFAULT_MAX_STATES_VISITED);
    setTimeLimitMs(DEFAULT_TIME_LIMIT_MS);
    setOutputPath(DEFAULT_OUTPUT);
    setOutputPathDirty(false);
    setShowExprCounts(DEFAULT_SHOW_EXPR_COUNTS);
    setSelectedN(null);
    setBestCostLimit(null);
    setLastFound(null);
    lastBestResponseRef.current = null;
  }

  function applyYearGame2026Preset() {
    setMode("best");
    setDigits(["2", "0", "2", "6"]);
    setMinTarget(1);
    setMaxTarget(100);
    setResultFilter(DEFAULT_RESULT_FILTER);
    setContinuationListEnabled(DEFAULT_CONTINUATION_LIST_ENABLED);
    setContinuationListSize(DEFAULT_CONTINUATION_LIST_SIZE);
    setConcat(true);
    setOrder(false);
    setOps({
      add: true,
      sub: true,
      mul: true,
      div: true,
      pow: true,
      root: false,
    });
    setPowZeroZeroIsOne(true);
    setSqrtStartDepth(1);
    setSqrtAfterDepth(1);
    setFactStartDepth(1);
    setFactAfterDepth(1);
    setDoubleFactStart(true);
    setDoubleFactAfter(true);
    setSqrStart(false);
    setSqrAfter(false);
    setCubeStart(false);
    setCubeAfter(false);
    setCbrtStart(false);
    setCbrtAfter(false);
    setInvStart(false);
    setInvAfter(false);
    setPctStart(false);
    setPctAfter(false);
    setSubfactStart(false);
    setSubfactAfter(false);
    setGammaStart(false);
    setGammaAfter(false);
    setDecStart(true);
    setRepeatStartMaxLen(0);
    setRepeatBlockMaxLen(0);
    setKeepPerValue(6);
    setMaxCandidatesGenerated(0);
    setMaxStatesVisited(0);
    setTimeLimitMs(0);
    setOutputPath("2-0-2-6#1.txt");
    setOutputPathDirty(false);
    setShowExprCounts(false);
    setSelectedN(null);
    setBestCostLimit(null);
    setLastFound(null);
    lastBestResponseRef.current = null;
  }

  function renderTextReportBest(resp: SolveResponse): string {
    const opsText = `${ops.add ? "+" : ""}${ops.sub ? "-" : ""}${ops.mul ? "*" : ""}${ops.div ? "/" : ""}${ops.pow ? "^" : ""}${ops.root ? "root" : ""}`;
    const lines: string[] = [];
    lines.push("Telraam (digit-solver)");
    lines.push("=====================");
    lines.push("");
    lines.push(`Digits: ${digitsString.split(",").join("-")}`);
    lines.push(`Ops: ${opsText || "(none)"}`);
    lines.push(`Pow 0^0=1: ${powZeroZeroIsOne ? "yes" : "no"}`);
    lines.push(`Concatenation: ${concat ? "yes" : "no"}`);
    lines.push(`Order (Volgorde): ${order ? "yes" : "no"}`);
    lines.push(`Unary sqrt: start_depth=${sqrtStartDepth}, after_depth=${sqrtAfterDepth}`);
    lines.push(`Unary factorial: start_depth=${factStartDepth}, after_depth=${factAfterDepth}`);
    lines.push(`Unary double factorial: start=${doubleFactStart}, after=${doubleFactAfter}`);
    lines.push(`Unary square: start=${sqrStart}, after=${sqrAfter}`);
    lines.push(`Unary cube: start=${cubeStart}, after=${cubeAfter}`);
    lines.push(`Unary cube root: start=${cbrtStart}, after=${cbrtAfter}`);
    lines.push(`Unary inv: start=${invStart}, after=${invAfter}`);
    lines.push(`Unary percent: start=${pctStart}, after=${pctAfter}`);
    lines.push(`Unary subfactorial: start=${subfactStart}, after=${subfactAfter}`);
    lines.push(`Unary gamma: start=${gammaStart}, after=${gammaAfter}`);
    lines.push(`Decimal start: ${decStart ? "yes" : "no"}`);
    lines.push(`Repeating decimal max len (.xxr): ${repeatStartMaxLen}`);
    lines.push(`Repeating decimal block max len (.(xx)r): ${repeatBlockMaxLen}`);
    lines.push(
      `Budget: max_candidates_generated=${maxCandidatesGenerated || "(none)"}, max_states_visited=${maxStatesVisited || "(none)"}, time_limit_ms=${timeLimitMs || "(none)"}`,
    );
    lines.push(`Range: ${minTarget}..${maxTarget}`);
    lines.push(`Found: ${resp.found}`);
    lines.push(`Smallest missing: ${resp.smallest_missing ?? "(none)"}`);
    lines.push(`Candidates generated: ${resp.stats.candidates_generated}`);
    lines.push(`Candidates kept: ${resp.stats.candidates_kept}`);
    lines.push(`States visited: ${resp.stats.states_visited}`);
    lines.push(
      `Timing (ms): seed=${resp.stats.seed_ms} combine=${resp.stats.combine_ms} prune=${resp.stats.prune_ms}`,
    );
    lines.push(`Elapsed: ${resp.stats.elapsed_ms} ms`);
    lines.push(`Stopped early: ${resp.stats.stopped_early ? "yes" : "no"}`);
    lines.push("");
    for (const r of resp.results) {
      lines.push(`${r.n} = ${r.expr ?? "?"}`);
    }
    lines.push("");
    return lines.join("\n");
  }

  function renderTextReportAll(resp: SolveAllResponse): string {
    const opsText = `${ops.add ? "+" : ""}${ops.sub ? "-" : ""}${ops.mul ? "*" : ""}${ops.div ? "/" : ""}${ops.pow ? "^" : ""}${ops.root ? "root" : ""}`;
    const lines: string[] = [];
    lines.push("Telraam (digit-solver)");
    lines.push("=====================");
    lines.push("");
    lines.push(`Digits: ${digitsString.split(",").join("-")}`);
    lines.push(`Ops: ${opsText || "(none)"}`);
    lines.push(`Pow 0^0=1: ${powZeroZeroIsOne ? "yes" : "no"}`);
    lines.push(`Concatenation: ${concat ? "yes" : "no"}`);
    lines.push(`Order (Volgorde): ${order ? "yes" : "no"}`);
    lines.push(`Unary sqrt: start_depth=${sqrtStartDepth}, after_depth=${sqrtAfterDepth}`);
    lines.push(`Unary factorial: start_depth=${factStartDepth}, after_depth=${factAfterDepth}`);
    lines.push(`Unary double factorial: start=${doubleFactStart}, after=${doubleFactAfter}`);
    lines.push(`Unary square: start=${sqrStart}, after=${sqrAfter}`);
    lines.push(`Unary cube: start=${cubeStart}, after=${cubeAfter}`);
    lines.push(`Unary cube root: start=${cbrtStart}, after=${cbrtAfter}`);
    lines.push(`Unary inv: start=${invStart}, after=${invAfter}`);
    lines.push(`Unary percent: start=${pctStart}, after=${pctAfter}`);
    lines.push(`Unary subfactorial: start=${subfactStart}, after=${subfactAfter}`);
    lines.push(`Unary gamma: start=${gammaStart}, after=${gammaAfter}`);
    lines.push(`Decimal start: ${decStart ? "yes" : "no"}`);
    lines.push(`Repeating decimal max len (.xxr): ${repeatStartMaxLen}`);
    lines.push(`Repeating decimal block max len (.(xx)r): ${repeatBlockMaxLen}`);
    lines.push(
      `Budget: max_candidates_generated=${maxCandidatesGenerated || "(none)"}, max_states_visited=${maxStatesVisited || "(none)"}, time_limit_ms=${timeLimitMs || "(none)"}`,
    );
    lines.push(`Range: ${minTarget}..${maxTarget}`);
    lines.push(`Found: ${resp.found}`);
    lines.push(`Smallest missing: ${resp.smallest_missing ?? "(none)"}`);
    lines.push(`Candidates generated: ${resp.stats.candidates_generated}`);
    lines.push(`Candidates kept: ${resp.stats.candidates_kept}`);
    lines.push(`States visited: ${resp.stats.states_visited}`);
    lines.push(
      `Timing (ms): seed=${resp.stats.seed_ms} combine=${resp.stats.combine_ms} prune=${resp.stats.prune_ms}`,
    );
    lines.push(`Elapsed: ${resp.stats.elapsed_ms} ms`);
    lines.push(`Stopped early: ${resp.stats.stopped_early ? "yes" : "no"}`);
    lines.push("");

    for (const r of resp.results) {
      lines.push(`${r.n} = ${r.exprs[0] ?? "?"}`);
    }

    lines.push("");
    lines.push("====================================");
    lines.push("");

    for (const r of resp.results) {
      for (const e of r.exprs) {
        lines.push(`${r.n} = ${e}`);
      }
    }

    lines.push("");
    return lines.join("\n");
  }

  async function writeToFile(path: string, contents: string, label: string) {
    if (!path.trim()) {
      setError("Output path is empty.");
      return;
    }

    setError(null);
    setIsSaving(true);
    setLog((prev) => [...prev, `${label}: ${path}…`]);
    try {
      await invoke("save_text_file", { path, contents });
      setLog((prev) => [...prev, `${label}: done.`]);
    } catch (e) {
      const msg = typeof e === "string" ? e : JSON.stringify(e);
      setError(msg);
      setLog((prev) => [...prev, `${label} failed: ${msg}`]);
    } finally {
      setIsSaving(false);
    }
  }

  async function saveToFile() {
    const activeResponse = mode === "best" ? responseBest : responseAll;
    if (!activeResponse) {
      setError("Nothing to save yet. Run the solver first.");
      return;
    }

    const contents =
      mode === "best"
        ? renderTextReportBest(activeResponse as SolveResponse)
        : renderTextReportAll(activeResponse as SolveAllResponse);

    await writeToFile(outputPath, contents, "Save");
  }

  async function previewToFile() {
    const activeResponse = mode === "best" ? responseBest : responseAll;
    if (!activeResponse) {
      setError("Nothing to preview yet. Start the solver first.");
      return;
    }

    const previewPath = previewPathFromOutputPath(outputPath);
    const contents =
      mode === "best"
        ? renderTextReportBest(activeResponse as SolveResponse)
        : renderTextReportAll(activeResponse as SolveAllResponse);

    await writeToFile(previewPath, contents, "Preview");
  }

  async function closeApp() {
    try {
      await getCurrentWindow().close();
    } catch (e) {
      const msg = typeof e === "string" ? e : JSON.stringify(e);
      setError(msg);
      setLog((prev) => [...prev, `Close failed: ${msg}`]);
    }
  }

  async function cancelSolve() {
    if (!isRunning || mode !== "best") return;

    const run_id = bestRunIdRef.current;
    if (!run_id) return;

    setCancelRequested(true);
    setLog((prev) => [...prev, "Cancel requested…"]);
    try {
      await invoke("cancel_solve_best", { run_id });
    } catch (e) {
      const msg = typeof e === "string" ? e : JSON.stringify(e);
      setError(msg);
      setLog((prev) => [...prev, `Cancel failed: ${msg}`]);
      setCancelRequested(false);
    }
  }

  async function runSolve() {
    setError(null);
    setSelectedN(null);
    setBestCostLimit(null);
    setLastFound(null);
    lastBestResponseRef.current = null;

    const digitCount = digitsString.split(",").filter(Boolean).length;
    if (digitCount !== 3 && digitCount !== 4) {
      setError("Enter exactly 3 or 4 digits.");
      return;
    }
    if (!Number.isFinite(minTarget) || !Number.isFinite(maxTarget)) {
      setError("Range values must be valid numbers.");
      return;
    }
    if (minTarget > maxTarget) {
      setError("Min must be ≤ Max.");
      return;
    }
    if (!ops.add && !ops.sub && !ops.mul && !ops.div && !ops.pow && !ops.root) {
      setError("Enable at least one binary operator (+, −, ×, ÷, ^, root).");
      return;
    }

    if (!outputPathDirty) {
      const digitsHyphen = digitsHyphenFromCsv(digitsString);
      const run = nextRunNumber(digitsHyphen);
      setOutputPath(defaultOutputPath(digitsHyphen, run));
    }

    const sqrtStartDepthClamped = Math.max(0, Math.min(3, Math.trunc(sqrtStartDepth)));
    const sqrtAfterDepthClamped = Math.max(0, Math.min(3, Math.trunc(sqrtAfterDepth)));
    const factStartDepthClamped = Math.max(0, Math.min(2, Math.trunc(factStartDepth)));
    const factAfterDepthClamped = Math.max(0, Math.min(2, Math.trunc(factAfterDepth)));
    const repeatStartMaxLenClamped = Math.max(0, Math.min(4, Math.trunc(repeatStartMaxLen)));
    const repeatBlockMaxLenClamped = Math.max(0, Math.min(4, Math.trunc(repeatBlockMaxLen)));
    const keepPerValueClamped = Math.max(1, safeInt(keepPerValue, 6));
    const maxCandidatesGeneratedClamped = Math.max(0, safeInt(maxCandidatesGenerated, 0));
    const maxStatesVisitedClamped = Math.max(0, safeInt(maxStatesVisited, 0));
    const timeLimitMsClamped = Math.max(0, safeInt(timeLimitMs, 0));

    const request: SolveRequest = {
      digits: digitsString,
      min: Math.trunc(minTarget),
      max: Math.trunc(maxTarget),
      concat,
      order,
      pow_zero_zero_is_one: powZeroZeroIsOne,
      sqrt_start_depth: sqrtStartDepthClamped,
      sqrt_after_depth: sqrtAfterDepthClamped,
      fact_start_depth: factStartDepthClamped,
      fact_after_depth: factAfterDepthClamped,
      double_fact_start: doubleFactStart,
      double_fact_after: doubleFactAfter,
      sqr_start: sqrStart,
      sqr_after: sqrAfter,
      cube_start: cubeStart,
      cube_after: cubeAfter,
      cbrt_start: cbrtStart,
      cbrt_after: cbrtAfter,
      inv_start: invStart,
      inv_after: invAfter,
      pct_start: pctStart,
      pct_after: pctAfter,
      subfact_start: subfactStart,
      subfact_after: subfactAfter,
      gamma_start: gammaStart,
      gamma_after: gammaAfter,
      dec_start: decStart,
      repeat_start_max_len: repeatStartMaxLenClamped,
      repeat_block_max_len: repeatBlockMaxLenClamped,
      ops,
      keep_per_value: keepPerValueClamped,
      max_candidates_generated: maxCandidatesGeneratedClamped,
      max_states_visited: maxStatesVisitedClamped,
      time_limit_ms: timeLimitMsClamped,
    };

    if (mode === "best") {
      const cached = loadCachedBest(request);
      if (cached) {
        setResponseBest(cached);
        setResponseAll(null);
        setIsRunning(false);
        setCancelRequested(false);
        setLog((prev) => [...prev, `Cache hit: best-mode results loaded.`]);
        let last: { n: number; expr: string } | null = null;
        for (const r of cached.results) {
          if (r.expr) last = { n: r.n, expr: r.expr };
        }
        if (last) setLastFound(last);
        return;
      }
    }

    setIsRunning(true);
    const started = performance.now();

    if (mode === "best") {
      const minN = Math.trunc(minTarget);
      const maxN = Math.trunc(maxTarget);
      const results: SolveLine[] = [];
      for (let n = minN; n <= maxN; n++) results.push({ n, expr: null });
      const blank: SolveResponse = {
        results,
        found: 0,
        smallest_missing: minN,
        stats: {
          candidates_generated: 0,
          candidates_kept: 0,
          states_visited: 0,
          seed_ms: 0,
          combine_ms: 0,
          prune_ms: 0,
          elapsed_ms: 0,
          stopped_early: false,
        },
      };
      setResponseBest(blank);
      lastBestResponseRef.current = blank;
      setResponseAll(null);
    } else {
      const minN = Math.trunc(minTarget);
      const maxN = Math.trunc(maxTarget);
      const results: SolveAllLine[] = [];
      for (let n = minN; n <= maxN; n++) results.push({ n, exprs: [] });
      setResponseAll({
        results,
        found: 0,
        smallest_missing: minN,
        stats: {
          candidates_generated: 0,
          candidates_kept: 0,
          states_visited: 0,
          seed_ms: 0,
          combine_ms: 0,
          prune_ms: 0,
          elapsed_ms: 0,
          stopped_early: false,
        },
      });
      setResponseBest(null);
      lastBestResponseRef.current = null;
    }

    setLog((prev) => [
      ...prev,
      `Solve started: mode=${mode} digits=${request.digits} range=${request.min}..${request.max} concat=${request.concat} order=${request.order} pow_0^0=${request.pow_zero_zero_is_one} sqrt_start=${request.sqrt_start_depth} sqrt_after=${request.sqrt_after_depth} fact_start=${request.fact_start_depth} fact_after=${request.fact_after_depth} dfact_start=${request.double_fact_start} dfact_after=${request.double_fact_after} sqr_start=${request.sqr_start} sqr_after=${request.sqr_after} cube_start=${request.cube_start} cube_after=${request.cube_after} cbrt_start=${request.cbrt_start} cbrt_after=${request.cbrt_after} inv_start=${request.inv_start} inv_after=${request.inv_after} pct_start=${request.pct_start} pct_after=${request.pct_after} subfact_start=${request.subfact_start} subfact_after=${request.subfact_after} gamma_start=${request.gamma_start} gamma_after=${request.gamma_after} dec=${request.dec_start} rep_max=${request.repeat_start_max_len} rep_block_max=${request.repeat_block_max_len}`,
    ]);

    if (mode === "best") {
      const run_id = bestRunIdRef.current + 1;
      bestRunIdRef.current = run_id;
      bestRunRequestRef.current = request;
      setCancelRequested(false);

      try {
        await invoke("start_solve_best_progressive", { run_id, request });
        setLog((prev) => [...prev, `Progressive search started (run_id=${run_id}).`]);
      } catch (e) {
        const msg = typeof e === "string" ? e : JSON.stringify(e);
        setError(msg);
        setLog((prev) => [...prev, `Solve failed: ${msg}`]);
        setIsRunning(false);
      }
      return;
    }

    try {
      const resp = await invoke<SolveAllResponse>("solve_all", { request });
      const ms = Math.round(performance.now() - started);
      setResponseAll(resp);
      setBestCostLimit(null);
      setLog((prev) => [...prev, `Solve finished in ${ms} ms. Found=${resp.found}.`]);
    } catch (e) {
      const msg = typeof e === "string" ? e : JSON.stringify(e);
      setError(msg);
      setLog((prev) => [...prev, `Solve failed: ${msg}`]);
    } finally {
      setIsRunning(false);
    }
  }

  const activeFound = mode === "best" ? responseBest?.found : responseAll?.found;
  const activeSmallestMissing =
    mode === "best" ? responseBest?.smallest_missing : responseAll?.smallest_missing;
  const activeStats = mode === "best" ? responseBest?.stats : responseAll?.stats;
  const hasActiveResponse = mode === "best" ? !!responseBest : !!responseAll;
  const previewPath = useMemo(() => previewPathFromOutputPath(outputPath), [outputPath]);
  const currentTarget =
    activeSmallestMissing === null
      ? "(done)"
      : activeSmallestMissing !== undefined
        ? activeSmallestMissing
        : "—";
  const filteredBestResults = useMemo(() => {
    if (!responseBest) return [];
    if (resultFilter === "all") return responseBest.results;
    if (resultFilter === "found") return responseBest.results.filter((r) => !!r.expr);
    return responseBest.results.filter((r) => !r.expr);
  }, [responseBest, resultFilter]);
  const filteredAllResults = useMemo(() => {
    if (!responseAll) return [];
    if (resultFilter === "all") return responseAll.results;
    if (resultFilter === "found") return responseAll.results.filter((r) => r.exprs.length > 0);
    return responseAll.results.filter((r) => r.exprs.length === 0);
  }, [responseAll, resultFilter]);
  const continuationListCount = Math.max(
    0,
    safeInt(continuationListSize, DEFAULT_CONTINUATION_LIST_SIZE),
  );
  const continuationList = useMemo(() => {
    if (!continuationListEnabled) return [];
    if (continuationListCount === 0) return [];

    const missing: number[] = [];
    if (mode === "best" && responseBest) {
      for (const r of responseBest.results) {
        if (!r.expr) missing.push(r.n);
      }
    } else if (mode === "all" && responseAll) {
      for (const r of responseAll.results) {
        if (r.exprs.length === 0) missing.push(r.n);
      }
    }
    return missing.slice(0, continuationListCount);
  }, [continuationListEnabled, continuationListCount, mode, responseBest, responseAll]);
  const continuationListText = continuationList.length > 0 ? continuationList.join(", ") : "—";

  const solveView = (
    <div className="grid">
      <section className="panel">
        <h2>Inputs</h2>

        <div className="field">
          <label>Digits (3 or 4)</label>
          <div className="digits">
            {digits.map((d, i) => (
              <input
                key={i}
                inputMode="numeric"
                className="digit"
                value={d}
                maxLength={1}
                onChange={(e) => updateDigit(i, e.target.value)}
                disabled={isRunning}
                aria-label={`Digit ${i + 1}`}
              />
            ))}
          </div>
          <div className="hint">Allowed: exactly 3 or 4 digits total.</div>
        </div>

        <div className="row">
          <div className="field">
            <label>From</label>
            <input
              inputMode="numeric"
              value={minTarget}
              onChange={(e) => setMinTarget(Number(e.target.value))}
              disabled={isRunning}
            />
          </div>
          <div className="field">
            <label>To</label>
            <input
              inputMode="numeric"
              value={maxTarget}
              onChange={(e) => setMaxTarget(Number(e.target.value))}
              disabled={isRunning}
            />
          </div>
        </div>

        <div className="field">
          <label>Mode</label>
          <div className="inlineRadios">
            <label className="check">
              <input
                type="radio"
                name="mode"
                checked={mode === "best"}
                onChange={() => setMode("best")}
                disabled={isRunning}
              />
              Best
            </label>
            <label className="check">
              <input
                type="radio"
                name="mode"
                checked={mode === "all"}
                onChange={() => setMode("all")}
                disabled={isRunning}
              />
              All (limited)
            </label>
          </div>
        </div>

        <div className="row">
          <div className="field">
            <label className="check">
              <input
                type="checkbox"
                checked={continuationListEnabled}
                onChange={(e) => setContinuationListEnabled(e.target.checked)}
                disabled={isRunning}
              />
              Continuation list (next missing n)
            </label>
            <div className="hint">Shows the next missing targets in the Status panel.</div>
          </div>
          <div className="field">
            <label>Count</label>
            <input
              inputMode="numeric"
              value={continuationListSize}
              onChange={(e) => setContinuationListSize(Number(e.target.value))}
              disabled={isRunning || !continuationListEnabled}
            />
          </div>
        </div>

        <div className="buttons">
          <button onClick={runSolve} disabled={isRunning}>
            {isRunning ? "Running…" : "Start"}
          </button>
          <button
            onClick={cancelSolve}
            disabled={!isRunning || mode !== "best" || cancelRequested}
          >
            {cancelRequested ? "Canceling…" : "Cancel"}
          </button>
          <button
            onClick={() => {
              setResponseBest(null);
              setResponseAll(null);
              setSelectedN(null);
              setError(null);
              setLog([]);
              setBestCostLimit(null);
              setLastFound(null);
              lastBestResponseRef.current = null;
            }}
            disabled={isRunning}
          >
            Clear
          </button>
          <button onClick={closeApp} disabled={isRunning || isSaving}>
            Close
          </button>
        </div>

        <div className="field" style={{ marginTop: 12 }}>
          <label>Output file</label>
          <input
            value={outputPath}
            onChange={(e) => {
              setOutputPath(e.target.value);
              setOutputPathDirty(true);
            }}
            disabled={isRunning || isSaving}
            placeholder="e.g. 1-7-8-9#1.txt"
          />
          <div className="hint">Preview file: {previewPath || "—"}</div>
          <div className="buttons">
            <button onClick={saveToFile} disabled={isRunning || isSaving || !hasActiveResponse}>
              Save
            </button>
            <button onClick={previewToFile} disabled={isSaving || !hasActiveResponse}>
              Preview
            </button>
          </div>
        </div>

        {error ? <div className="error">{error}</div> : null}
      </section>

      <section className="panel">
        <h2>Status</h2>

        <div className="stats">
          <div className="stat">
            <div className="k">Found</div>
            <div className="v">{activeFound ?? "—"}</div>
          </div>
          <div className="stat">
            <div className="k">Smallest missing</div>
            <div className="v">{activeSmallestMissing ?? "—"}</div>
          </div>
          <div className="stat">
            <div className="k">Current target</div>
            <div className="v">{currentTarget}</div>
          </div>
          <div className="stat">
            <div className="k">Last found</div>
            <div className="v">
              {lastFound ? `${lastFound.n} = ${lastFound.expr}` : "—"}
            </div>
          </div>
          {continuationListEnabled ? (
            <div
              className="stat"
              style={{ gridColumn: "1 / -1", cursor: "copy" }}
              title="Click to copy"
              onClick={() =>
                navigator.clipboard.writeText(continuationListText).catch(() => undefined)
              }
              onKeyDown={(e) => {
                if (e.key !== "Enter" && e.key !== " ") return;
                e.preventDefault();
                navigator.clipboard.writeText(continuationListText).catch(() => undefined);
              }}
              role="button"
              tabIndex={0}
              aria-label={`Copy continuation list (next ${continuationListCount})`}
            >
              <div className="k">Continuation list (next {continuationListCount})</div>
              <div className="v">{continuationListText}</div>
            </div>
          ) : null}
          {showExprCounts ? (
            <>
              <div className="stat">
                <div className="k">States</div>
                <div className="v">{activeStats ? activeStats.states_visited : "—"}</div>
              </div>
              <div className="stat">
                <div className="k">Generated</div>
                <div className="v">{activeStats ? activeStats.candidates_generated : "—"}</div>
              </div>
              <div className="stat">
                <div className="k">Kept</div>
                <div className="v">{activeStats ? activeStats.candidates_kept : "—"}</div>
              </div>
              <div className="stat">
                <div className="k">Seed (ms)</div>
                <div className="v">{activeStats ? activeStats.seed_ms : "—"}</div>
              </div>
              <div className="stat">
                <div className="k">Combine (ms)</div>
                <div className="v">{activeStats ? activeStats.combine_ms : "—"}</div>
              </div>
              <div className="stat">
                <div className="k">Prune (ms)</div>
                <div className="v">{activeStats ? activeStats.prune_ms : "—"}</div>
              </div>
              <div className="stat">
                <div className="k">Elapsed (ms)</div>
                <div className="v">{activeStats ? activeStats.elapsed_ms : "—"}</div>
              </div>
              <div className="stat">
                <div className="k">Stopped early</div>
                <div className="v">{activeStats ? (activeStats.stopped_early ? "yes" : "no") : "—"}</div>
              </div>
              <div className="stat">
                <div className="k">Cost limit</div>
                <div className="v">{mode === "best" ? bestCostLimit ?? "—" : "—"}</div>
              </div>
            </>
          ) : null}
        </div>

        <div className="log" role="log" aria-label="Run log">
          {log.length === 0 ? (
            <div className="muted">Run logs appear here.</div>
          ) : (
            log.map((line, i) => (
              <div key={i} className="logLine">
                {line}
              </div>
            ))
          )}
        </div>
      </section>

      <section className="panel wide">
        <h2>Results</h2>

        {!hasActiveResponse ? (
          <div className="muted">Run the solver to see results.</div>
        ) : (
          <div className="results">
            <div className="row" style={{ marginBottom: 12 }}>
              <div className="field">
                <label>Filter</label>
                <select
                  value={resultFilter}
                  onChange={(e) => setResultFilter(e.target.value as ResultFilter)}
                  disabled={isRunning}
                >
                  <option value="all">All</option>
                  <option value="found">Found only</option>
                  <option value="missing">Missing only</option>
                </select>
              </div>
              <div className="field">
                <label>Visible</label>
                <input
                  value={
                    mode === "best"
                      ? `${filteredBestResults.length}/${responseBest?.results.length ?? 0}`
                      : `${filteredAllResults.length}/${responseAll?.results.length ?? 0}`
                  }
                  readOnly
                />
              </div>
            </div>
            <div className="resultsHeader">
              <div className="colN">n</div>
              <div className="colExpr">expression</div>
            </div>
            <div className="resultsBody">
              {mode === "best"
                ? filteredBestResults.map((r) => (
                    <div key={r.n} className={`resultsRow ${r.expr ? "" : "missing"}`}>
                      <div className="colN">{r.n}</div>
                      <div
                        className="colExpr"
                        title={r.expr ? "Click to copy" : undefined}
                        onClick={() => {
                          if (!r.expr) return;
                          navigator.clipboard.writeText(r.expr).catch(() => undefined);
                        }}
                        onKeyDown={(e) => {
                          if (!r.expr) return;
                          if (e.key !== "Enter" && e.key !== " ") return;
                          e.preventDefault();
                          navigator.clipboard.writeText(r.expr).catch(() => undefined);
                        }}
                        role={r.expr ? "button" : undefined}
                        tabIndex={r.expr ? 0 : -1}
                        aria-label={r.expr ? `Copy expression for ${r.n}` : undefined}
                        style={{ cursor: r.expr ? "copy" : "default" }}
                      >
                        {r.expr ?? "?"}
                      </div>
                    </div>
                  ))
                : filteredAllResults.map((r) => {
                    const best = r.exprs[0] ?? null;
                    return (
                      <div
                        key={r.n}
                        className={`resultsRow ${best ? "" : "missing"} ${selectedN === r.n ? "selected" : ""}`}
                        onClick={() => setSelectedN(r.n)}
                        onKeyDown={(e) => {
                          if (e.key !== "Enter" && e.key !== " ") return;
                          e.preventDefault();
                          setSelectedN(r.n);
                        }}
                        role="button"
                        tabIndex={0}
                        aria-label={`Select ${r.n} to view solutions`}
                        style={{ cursor: "pointer" }}
                      >
                        <div className="colN">{r.n}</div>
                        <div className="colExpr">
                          {best ?? "?"}{" "}
                          <span className="hint">{r.exprs.length > 0 ? `(${r.exprs.length})` : ""}</span>
                        </div>
                      </div>
                    );
                  })}
            </div>

            {mode === "all" && responseAll && selectedN !== null ? (
              <div className="details">
                <div className="detailsHeader">
                  Solutions for <strong>{selectedN}</strong>
                </div>
                <div className="detailsBody">
                  {(responseAll.results.find((r) => r.n === selectedN)?.exprs ?? []).length === 0 ? (
                    <div className="muted">No solutions.</div>
                  ) : (
                    (responseAll.results.find((r) => r.n === selectedN)?.exprs ?? []).map((e, i) => (
                      <div
                        key={i}
                        className="detailsLine"
                        onClick={() => navigator.clipboard.writeText(e).catch(() => undefined)}
                        onKeyDown={(ev) => {
                          if (ev.key !== "Enter" && ev.key !== " ") return;
                          ev.preventDefault();
                          navigator.clipboard.writeText(e).catch(() => undefined);
                        }}
                        title="Click to copy"
                        role="button"
                        tabIndex={0}
                        aria-label={`Copy solution for ${selectedN}`}
                      >
                        {e}
                      </div>
                    ))
                  )}
                </div>
              </div>
            ) : null}
          </div>
        )}
      </section>
    </div>
  );

  const settingsView = (
    <div className="grid">
      <section className="panel">
        <h2>Binary operations</h2>
        <div className="checks">
          <label className="check">
            <input
              type="checkbox"
              checked={ops.add}
              onChange={(e) => setOps((p) => ({ ...p, add: e.target.checked }))}
              disabled={isRunning}
            />
            Addition (+)
          </label>
          <label className="check">
            <input
              type="checkbox"
              checked={ops.sub}
              onChange={(e) => setOps((p) => ({ ...p, sub: e.target.checked }))}
              disabled={isRunning}
            />
            Subtraction (−)
          </label>
          <label className="check">
            <input
              type="checkbox"
              checked={ops.mul}
              onChange={(e) => setOps((p) => ({ ...p, mul: e.target.checked }))}
              disabled={isRunning}
            />
            Multiplication (×)
          </label>
          <label className="check">
            <input
              type="checkbox"
              checked={ops.div}
              onChange={(e) => setOps((p) => ({ ...p, div: e.target.checked }))}
              disabled={isRunning}
            />
            Division (÷)
          </label>
          <label className="check">
            <input
              type="checkbox"
              checked={ops.pow}
              onChange={(e) => setOps((p) => ({ ...p, pow: e.target.checked }))}
              disabled={isRunning}
            />
            Exponentiation (^)
          </label>
          <label className={`check ${!ops.pow ? "disabled" : ""}`}>
            <input
              type="checkbox"
              checked={powZeroZeroIsOne}
              onChange={(e) => setPowZeroZeroIsOne(e.target.checked)}
              disabled={isRunning || !ops.pow}
            />
            Treat 0^0 as 1 (00=1)
          </label>
          <label className="check">
            <input
              type="checkbox"
              checked={ops.root}
              onChange={(e) => setOps((p) => ({ ...p, root: e.target.checked }))}
              disabled={isRunning}
            />
            Root (root(n,x))
          </label>
        </div>
      </section>

      <section className="panel">
        <h2>Search settings</h2>
        <div className="checks">
          <label className="check">
            <input
              type="checkbox"
              checked={concat}
              onChange={(e) => setConcat(e.target.checked)}
              disabled={isRunning}
            />
            Concatenation
          </label>
          <div className="inlineRadios">
            <label className="check disabled">
              <input type="radio" name="concatOrder" checked={true} disabled />
              first
            </label>
            <label className="check disabled">
              <input type="radio" name="concatOrder" checked={false} disabled />
              last
            </label>
            <span className="hint">Enumeration order (legacy option; not implemented yet)</span>
          </div>
          <label className="check">
            <input
              type="checkbox"
              checked={order}
              onChange={(e) => setOrder(e.target.checked)}
              disabled={isRunning}
            />
            Order (Volgorde)
          </label>
          <label className="check">
            <input
              type="checkbox"
              checked={showExprCounts}
              onChange={(e) => setShowExprCounts(e.target.checked)}
              disabled={isRunning}
            />
            Show expression counts
          </label>
        </div>

        <div className="field">
          <label>Keep-per-value (K)</label>
          <input
            inputMode="numeric"
            value={keepPerValue}
            onChange={(e) => setKeepPerValue(Number(e.target.value))}
            disabled={isRunning}
          />
          <div className="hint">Higher values can find shorter expressions but increase work.</div>
        </div>

        <div className="row">
          <div className="field">
            <label>Max candidates generated (0 = none)</label>
            <input
              inputMode="numeric"
              value={maxCandidatesGenerated}
              onChange={(e) => setMaxCandidatesGenerated(Number(e.target.value))}
              disabled={isRunning}
            />
          </div>
          <div className="field">
            <label>Max states visited (0 = none)</label>
            <input
              inputMode="numeric"
              value={maxStatesVisited}
              onChange={(e) => setMaxStatesVisited(Number(e.target.value))}
              disabled={isRunning}
            />
          </div>
        </div>

        <div className="field">
          <label>Time limit (ms) (0 = none)</label>
          <input
            inputMode="numeric"
            value={timeLimitMs}
            onChange={(e) => setTimeLimitMs(Number(e.target.value))}
            disabled={isRunning}
          />
          <div className="hint">Budgets are best-effort. If they trigger, results may be incomplete.</div>
        </div>

        <div className="buttons">
          <button onClick={resetDefaults} disabled={isRunning}>
            Reset to defaults
          </button>
          <button onClick={applyYearGame2026Preset} disabled={isRunning}>
            Apply Year Game 2026 preset
          </button>
        </div>
      </section>

      <section className="panel">
        <h2>Unary (start digits)</h2>
        <div className="field">
          <label>sqrt nesting depth</label>
          <select
            value={sqrtStartDepth}
            onChange={(e) => setSqrtStartDepth(Number(e.target.value))}
            disabled={isRunning}
          >
            <option value={0}>0 (disabled)</option>
            <option value={1}>1 — sqrt(x)</option>
            <option value={2}>2 — sqrt(sqrt(x))</option>
            <option value={3}>3 — sqrt(sqrt(sqrt(x)))</option>
          </select>
          <div className="hint">
            Exact-only: sqrt is applied only when the result is a rational perfect square.
          </div>
        </div>
        <div className="checks">
          <label className="check">
            <input
              type="checkbox"
              checked={factStartDepth >= 1}
              onChange={(e) => setFactStartDepth(e.target.checked ? 1 : 0)}
              disabled={isRunning}
            />
            factorial (x!)
          </label>
          <label className={`check ${factStartDepth < 1 ? "disabled" : ""}`}>
            <input
              type="checkbox"
              checked={factStartDepth >= 2}
              onChange={(e) => setFactStartDepth(e.target.checked ? 2 : 1)}
              disabled={isRunning || factStartDepth < 1}
            />
            factorial twice (fac(fac))
          </label>
          <label className="check">
            <input
              type="checkbox"
              checked={doubleFactStart}
              onChange={(e) => setDoubleFactStart(e.target.checked)}
              disabled={isRunning}
            />
            double factorial (x!!)
          </label>
          <label className="check">
            <input
              type="checkbox"
              checked={sqrStart}
              onChange={(e) => setSqrStart(e.target.checked)}
              disabled={isRunning}
            />
            square (sqr(x))
          </label>
          <label className="check">
            <input
              type="checkbox"
              checked={cubeStart}
              onChange={(e) => setCubeStart(e.target.checked)}
              disabled={isRunning}
            />
            cube (cube(x))
          </label>
          <label className="check">
            <input
              type="checkbox"
              checked={cbrtStart}
              onChange={(e) => setCbrtStart(e.target.checked)}
              disabled={isRunning}
            />
            cube root (cbrt(x)) — exact only
          </label>
          <label className="check">
            <input
              type="checkbox"
              checked={invStart}
              onChange={(e) => setInvStart(e.target.checked)}
              disabled={isRunning}
            />
            reciprocal (inv(x))
          </label>
          <label className="check">
            <input
              type="checkbox"
              checked={pctStart}
              onChange={(e) => setPctStart(e.target.checked)}
              disabled={isRunning}
            />
            percent (x%)
          </label>
          <label className="check">
            <input
              type="checkbox"
              checked={subfactStart}
              onChange={(e) => setSubfactStart(e.target.checked)}
              disabled={isRunning}
            />
            subfactorial (!n) — integer-only
          </label>
          <label className="check">
            <input
              type="checkbox"
              checked={gammaStart}
              onChange={(e) => setGammaStart(e.target.checked)}
              disabled={isRunning}
            />
            gamma (gamma(n) = (n−1)!) — integer-only
          </label>
          <label className="check">
            <input
              type="checkbox"
              checked={decStart}
              onChange={(e) => setDecStart(e.target.checked)}
              disabled={isRunning}
            />
            decimal start (.digits)
          </label>
        </div>
        <div className="field">
          <label>repeating decimal max pattern length (.xxr)</label>
          <select
            value={repeatStartMaxLen}
            onChange={(e) => setRepeatStartMaxLen(Number(e.target.value))}
            disabled={isRunning}
          >
            <option value={0}>0 (disabled)</option>
            <option value={1}>1 — .xr</option>
            <option value={2}>2 — .xxr</option>
            <option value={3}>3 — .xxxr</option>
            <option value={4}>4 — .xxxxr</option>
          </select>
          <div className="hint">Example: .19r means 0.1999… (= 0.2).</div>
        </div>
        <div className="field">
          <label>repeating decimal block max pattern length (.(xx)r)</label>
          <select
            value={repeatBlockMaxLen}
            onChange={(e) => setRepeatBlockMaxLen(Number(e.target.value))}
            disabled={isRunning}
          >
            <option value={0}>0 (disabled)</option>
            <option value={2}>2 — .(xx)r</option>
            <option value={3}>3 — .(xxx)r</option>
            <option value={4}>4 — .(xxxx)r</option>
          </select>
          <div className="hint">Example: .(189)r means 0.189189…</div>
        </div>
        <div className="muted">More unary ops are planned.</div>
      </section>

      <section className="panel">
        <h2>Unary (after binary)</h2>
        <div className="field">
          <label>sqrt nesting depth</label>
          <select
            value={sqrtAfterDepth}
            onChange={(e) => setSqrtAfterDepth(Number(e.target.value))}
            disabled={isRunning}
          >
            <option value={0}>0 (disabled)</option>
            <option value={1}>1 — sqrt(x)</option>
            <option value={2}>2 — sqrt(sqrt(x))</option>
            <option value={3}>3 — sqrt(sqrt(sqrt(x)))</option>
          </select>
          <div className="hint">Keeping this split makes the search space manageable.</div>
        </div>
        <div className="checks">
          <label className="check">
            <input
              type="checkbox"
              checked={factAfterDepth >= 1}
              onChange={(e) => setFactAfterDepth(e.target.checked ? 1 : 0)}
              disabled={isRunning}
            />
            factorial (x!) after binary
          </label>
          <label className={`check ${factAfterDepth < 1 ? "disabled" : ""}`}>
            <input
              type="checkbox"
              checked={factAfterDepth >= 2}
              onChange={(e) => setFactAfterDepth(e.target.checked ? 2 : 1)}
              disabled={isRunning || factAfterDepth < 1}
            />
            factorial twice (fac(fac)) after binary
          </label>
          <label className="check">
            <input
              type="checkbox"
              checked={doubleFactAfter}
              onChange={(e) => setDoubleFactAfter(e.target.checked)}
              disabled={isRunning}
            />
            double factorial (x!!) after binary
          </label>
          <label className="check">
            <input
              type="checkbox"
              checked={sqrAfter}
              onChange={(e) => setSqrAfter(e.target.checked)}
              disabled={isRunning}
            />
            square (sqr(x)) after binary
          </label>
          <label className="check">
            <input
              type="checkbox"
              checked={cubeAfter}
              onChange={(e) => setCubeAfter(e.target.checked)}
              disabled={isRunning}
            />
            cube (cube(x)) after binary
          </label>
          <label className="check">
            <input
              type="checkbox"
              checked={cbrtAfter}
              onChange={(e) => setCbrtAfter(e.target.checked)}
              disabled={isRunning}
            />
            cube root (cbrt(x)) after binary — exact only
          </label>
          <label className="check">
            <input
              type="checkbox"
              checked={invAfter}
              onChange={(e) => setInvAfter(e.target.checked)}
              disabled={isRunning}
            />
            reciprocal (inv(x)) after binary
          </label>
          <label className="check">
            <input
              type="checkbox"
              checked={pctAfter}
              onChange={(e) => setPctAfter(e.target.checked)}
              disabled={isRunning}
            />
            percent (x%) after binary
          </label>
          <label className="check">
            <input
              type="checkbox"
              checked={subfactAfter}
              onChange={(e) => setSubfactAfter(e.target.checked)}
              disabled={isRunning}
            />
            subfactorial (!n) after binary — integer-only
          </label>
          <label className="check">
            <input
              type="checkbox"
              checked={gammaAfter}
              onChange={(e) => setGammaAfter(e.target.checked)}
              disabled={isRunning}
            />
            gamma (gamma(n) = (n−1)!) after binary — integer-only
          </label>
        </div>
        <div className="muted">More unary-after-binary ops are planned.</div>
      </section>

      <section className="panel wide">
        <h2>Notes</h2>
        <div className="muted">
          Current binary ops include + − × ÷, and optionally ^ and root(n,x). Unary ops include sqrt,
          factorial, double factorial, square, cube, cube root, reciprocal, percent, subfactorial, gamma,
          and decimal/repeating-decimal start numbers. Some ops are exact-only or integer-only.
        </div>
      </section>
    </div>
  );

  return (
    <div className="appShell">
      <header className="topbar">
        <div className="brand">
          <div className="title">Telraam</div>
          <div className="subtitle">Digit Solver</div>
        </div>
        <nav className="tabs" role="tablist" aria-label="Main tabs">
          <button
            className={`tab ${tab === "solve" ? "active" : ""}`}
            onClick={() => setTab("solve")}
            role="tab"
            aria-selected={tab === "solve"}
          >
            Telraam
          </button>
          <button
            className={`tab ${tab === "settings" ? "active" : ""}`}
            onClick={() => setTab("settings")}
            role="tab"
            aria-selected={tab === "settings"}
          >
            Settings
          </button>
        </nav>
      </header>

      <main className="content">{tab === "solve" ? solveView : settingsView}</main>
    </div>
  );
}

export default App;
