import { Head, Link } from '@inertiajs/react';

interface Props {
    error: {
        status: number;
        message: string;
    };
}

export default function Error({ error }: Props) {
    const notFound = error.status === 404;

    return (
        <>
            <Head title={notFound ? 'Tidak ditemukan' : 'Terjadi galat'} />
            <main className="flex min-h-screen flex-col items-center justify-center gap-4 px-6 text-center font-sans">
                <p className="text-6xl font-bold text-gray-500 tabular-nums">{error.status}</p>
                <h1 className="text-xl font-semibold">
                    {notFound ? 'Halaman ini tidak ada.' : 'Ada yang tidak beres di sisi kami.'}
                </h1>
                <p className="text-gray-600">
                    {notFound ? 'Mungkin tautannya salah ketik.' : 'Coba muat ulang sebentar lagi.'}
                </p>
                <Link href="/admin" className="mt-2 font-semibold text-blue-700 underline underline-offset-4">
                    Kembali ke panel
                </Link>
            </main>
        </>
    );
}
