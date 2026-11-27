export class ApiError extends Error {
  status: number;
  constructor(message: string, status: number) {
    super(message);
    this.status = status;
  }
}

export async function apiRequest<T>(
  path: string,
  options: RequestInit = {},
): Promise<T> {
  const headers: Record<string, string> = {
    ...(options.headers as Record<string, string> | undefined),
  };
  if (options.body && !headers['Content-Type']) {
    headers['Content-Type'] = 'application/json';
  }

  const resp = await fetch(`/api${path}`, {
    ...options,
    headers,
    credentials: 'include',
  });

  const text = await resp.text();
  let data: unknown = null;
  if (text) {
    try {
      data = JSON.parse(text);
    } catch {
      const isHtml = text.trimStart().startsWith('<');
      data = {
        error: isHtml
          ? `Server unavailable (HTTP ${resp.status}). Please check that the backend is running.`
          : text,
      };
    }
  }

  if (!resp.ok) {
    const errMsg =
      (data as { error?: string } | null)?.error ||
      `Request failed (${resp.status})`;
    throw new ApiError(errMsg, resp.status);
  }

  return data as T;
}
