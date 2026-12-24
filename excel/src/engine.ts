import type { ThinfilmModule } from "../../wasm/js/thinfilm.js";

/** Excel error codes that the custom functions raise. */
export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";

/** Makes the error object for a code; part 4 passes `CustomFunctions.Error`. */
export type ErrorFactory = (code: ExcelErrorCode, message: string) => Error;

const STATUS_INVALID_INPUT = 1;
const STATUS_NO_VALUE = 2;
const STATUS_BAD_STD_DEV = 6;
const STATUS_BAD_CORRELATION = 7;
const STATUS_UNAVAILABLE = 8;

let current: ThinfilmModule | undefined;

function defaultFactory(code: ExcelErrorCode, message: string): Error {
  const error = new Error(message);
  error.name = code;
  return error;
}

let factory: ErrorFactory = defaultFactory;

/** Error cell for an unavailable output: #N/A with the reason. */
export function notAvailable(reason: string): Error {
  return factory("#N/A", reason);
}

/** Sets the loaded wasm module that all functions use. */
export function setEngine(module: ThinfilmModule): void {
  current = module;
}

/** Returns the loaded wasm module; throws before `setEngine`. */
export function engine(): ThinfilmModule {
  if (current === undefined) {
    throw new Error("the thinfilm engine is not loaded: call setEngine first");
  }
  return current;
}

/** Sets the factory of Excel errors. */
export function setErrorFactory(next: ErrorFactory): void {
  factory = next;
}

interface WrapperError {
  readonly status: number;
  readonly input: string;
  readonly reason: string;
}

function isWrapperError(error: unknown): error is Error & WrapperError {
  return (
    error instanceof Error &&
    error.name === "ThinfilmError" &&
    typeof (error as Partial<WrapperError>).status === "number"
  );
}

/**
 * Runs a wrapper call and maps a `ThinfilmError` to an Excel error: invalid input and no value
 * give `#NUM!` (invalid input names the input), other kinds give `#VALUE!`. Other exceptions pass.
 */
export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error: unknown) {
    if (!isWrapperError(error)) {
      throw error;
    }
    // The low byte holds the kind; higher bits identify the argument position.
    const kind = error.status & 0xff;
    if (kind === STATUS_INVALID_INPUT) {
      throw factory("#NUM!", `invalid input "${error.input}": ${error.reason}`);
    }
    if (kind === STATUS_NO_VALUE) {
      throw factory("#NUM!", `no value: ${error.reason}`);
    }
    if (kind === STATUS_BAD_STD_DEV || kind === STATUS_BAD_CORRELATION) {
      throw factory("#NUM!", `invalid input "${error.input}": ${error.reason}`);
    }
    if (kind === STATUS_UNAVAILABLE) {
      throw factory("#NUM!", `unavailable: ${error.reason}`);
    }
    throw factory("#VALUE!", error.message);
  }
}
