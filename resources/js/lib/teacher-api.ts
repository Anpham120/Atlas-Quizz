export class ApiError extends Error {
    constructor(
        public readonly status: number,
        message: string,
    ) {
        super(message);
    }
}

export async function atlasApi<T>(
    path: string,
    method = 'GET',
    data?: unknown,
    headers?: Record<string, string>,
): Promise<T> {
    const token = document.cookie
        .split('; ')
        .find((part) => part.startsWith('XSRF-TOKEN='))
        ?.slice('XSRF-TOKEN='.length);
    const response = await fetch(path, {
        method,
        cache: 'no-store',
        headers: {
            Accept: 'application/json',
            ...headers,
            ...(token ? { 'X-XSRF-TOKEN': decodeURIComponent(token) } : {}),
            ...(data === undefined ? {} : { 'Content-Type': 'application/json' }),
        },
        body: data === undefined ? undefined : JSON.stringify(data),
    });
    if (response.status === 204) return undefined as T;
    if (response.ok) {
        return (await response.json()) as T;
    }
    const error = (await response.json().catch(() => null)) as { message?: string } | null;
    const message = {
        401: 'Phiên đăng nhập đã hết hạn.',
        413: 'Nội dung vượt quá giới hạn dung lượng.',
        419: 'Phiên đã hết hạn. Hãy tải lại trang.',
        429: 'Có quá nhiều yêu cầu. Vui lòng thử lại sau.',
    }[response.status];
    throw new ApiError(response.status, message ?? error?.message ?? 'Yêu cầu thất bại. Vui lòng thử lại.');
}

export function teacherApi<T>(path: string, method = 'GET', data?: unknown): Promise<T> {
    return atlasApi(`/api/v1/admin/${path}`, method, data);
}
