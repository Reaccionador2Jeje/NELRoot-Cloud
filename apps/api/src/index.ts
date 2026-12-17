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

export default {
  async fetch(request: Request, env: Env): Promise<Response> {
    const url = new URL(request.url);

    if (request.method === "GET" && url.pathname === "/health") {
      return json({
        status: "ok",
        service: env.APP_NAME ?? "nelroot-cloud-api",
        api_version: "v1",
        execution_enabled: false,
      });
    }

    if (url.pathname === "/v1/shells" && request.method === "POST") {
      // Deliberately fail closed until authentication, durable state,
      // provider identity, and a reviewed isolation backend are available.
      return json({
        error: "shell_execution_unavailable",
        message: "Public shell provisioning is not enabled in this build.",
      }, 503);
    }

    return json({
      error: "not_found",
      message: "See the API contract in docs/API.md.",
    }, 404);
  },
};
