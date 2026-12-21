/* eslint-disable no-console */
import { Code, ConnectError, type Interceptor } from "@connectrpc/connect";

const STYLE = {
  ok: "background:#10b981;color:#052e16;padding:1px 6px;border-radius:4px;font-weight:600",
  stream:
    "background:#38bdf8;color:#082f49;padding:1px 6px;border-radius:4px;font-weight:600",
  cancel:
    "background:#52525b;color:#e4e4e7;padding:1px 6px;border-radius:4px;font-weight:600",
  err: "background:#ef4444;color:#fff;padding:1px 6px;border-radius:4px;font-weight:600",
  dim: "color:#9ca3af;font-weight:400",
};

export const loggerInterceptor: Interceptor = (next) => async (req) => {
  const method = req.method.name;
  const start = performance.now();

  try {
    const res = await next(req);
    const ms = (performance.now() - start).toFixed(1);

    const badge = res.stream ? STYLE.stream : STYLE.ok;
    const label = res.stream ? "STREAM" : "RPC";

    console.groupCollapsed(
      `%c${label}%c ${method} %c${ms}ms`,
      badge,
      "font-weight:600",
      STYLE.dim,
    );
    if (!req.stream) console.log("req:", req.message);
    if (!res.stream) console.log("res:", res.message);
    console.groupEnd();

    return res;
  } catch (err) {
    const ms = (performance.now() - start).toFixed(1);
    const isCanceled =
      err instanceof ConnectError && err.code === Code.Canceled;

    console.groupCollapsed(
      `%c${isCanceled ? "ABORT" : "ERR"}%c ${method} %c${ms}ms`,
      isCanceled ? STYLE.cancel : STYLE.err,
      "font-weight:600",
      STYLE.dim,
    );
    if (!req.stream) console.log("req:", req.message);
    console.log("err:", err);
    console.groupEnd();

    throw err;
  }
};
