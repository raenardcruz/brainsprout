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
      let errText = text;
      if (isHtml) {
        errText =
          resp.status === 504 || resp.status === 524
            ? `Request timed out (HTTP ${resp.status}). The AI took too long to respond — please try again.`
            : `Server unavailable (HTTP ${resp.status}). Please check that the backend is running.`;
      }
      data = {
        error: errText,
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

export async function apiUpload<T>(path: string, formData: FormData): Promise<T> {
  const resp = await fetch(`/api${path}`, {
    method: 'POST',
    body: formData,
    credentials: 'include',
  });
  const text = await resp.text();
  let data: unknown = null;
  if (text) {
    try {
      data = JSON.parse(text);
    } catch {
      data = { error: text };
    }
  }
  if (!resp.ok) {
    const errMsg =
      (data as { error?: string } | null)?.error || `Upload failed (${resp.status})`;
    throw new ApiError(errMsg, resp.status);
  }
  return data as T;
}
