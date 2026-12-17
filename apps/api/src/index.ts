export interface Env {
  APP_NAME?: string;
}

const json = (body: unknown, status = 200): Response =>
  Response.json(body, {
    status,
    headers: {
      "Cache-Control": "no-store",
      "X-Content-Type-Options": "nosniff",
    },
  });

const unavailable = (feature: string): Response =>
  json({
    error: feature + "_unavailable",
    message: "This capability is not enabled in this build. No state was changed.",
  }, 503);

export default {
  async fetch(request: Request, env: Env): Promise<Response> {
    const url = new URL(request.url);
    const path = url.pathname;

    if (request.method === "GET" && path === "/health") {
      return json({
        status: "ok",
        service: env.APP_NAME ?? "nelroot-cloud-api",
        api_version: "v1",
        execution_enabled: false,
        node_enrollment_enabled: false,
      });
    }

    if (path === "/v1/shells" || path.startsWith("/v1/shells/")) {
      if (request.method === "POST" || request.method === "DELETE") {
        return unavailable("shell_execution");
      }
      return unavailable("shell_api");
    }

    if (path === "/v1/nodes" || path.startsWith("/v1/nodes/")) {
      if (request.method === "POST") {
        return unavailable("node_enrollment");
      }
      return unavailable("node_registry");
    }

    return json({
      error: "not_found",
      message: "See the API contract in docs/API.md.",
    }, 404);
  },
};
