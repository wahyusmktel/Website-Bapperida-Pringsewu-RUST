import Swal from 'sweetalert2';

/**
 * Standard SweetAlert2 configuration for BAPPERIDA Kabupaten Pringsewu.
 * Enforces official palette (#024425 primary, #006c3a secondary),
 * crisp non-AI-slop geometry (rounded-md / rounded-lg), and Plus Jakarta Sans font.
 */
const defaultCustomClasses = {
    popup: 'rounded-lg shadow-2xl border border-slate-200 p-6 font-sans text-slate-800 bg-white',
    title: 'text-lg font-bold text-[#024425] mb-1.5 tracking-tight font-sans',
    htmlContainer: 'text-sm text-slate-600 leading-relaxed font-sans',
    confirmButton:
        'inline-flex items-center justify-center px-5 py-2.5 rounded-md font-semibold text-xs tracking-wide text-white bg-[#024425] hover:bg-[#006c3a] active:scale-[0.98] transition-all duration-150 shadow-xs mx-1 cursor-pointer outline-none focus:ring-2 focus:ring-[#006c3a] focus:ring-offset-2 font-sans',
    cancelButton:
        'inline-flex items-center justify-center px-5 py-2.5 rounded-md font-semibold text-xs tracking-wide text-slate-700 bg-slate-100 hover:bg-slate-200 border border-slate-200 active:scale-[0.98] transition-all duration-150 mx-1 cursor-pointer outline-none focus:ring-2 focus:ring-slate-400 focus:ring-offset-2 font-sans',
    denyButton:
        'inline-flex items-center justify-center px-5 py-2.5 rounded-md font-semibold text-xs tracking-wide text-white bg-rose-700 hover:bg-rose-800 active:scale-[0.98] transition-all duration-150 mx-1 cursor-pointer font-sans',
};

const bapperidaSwal = Swal.mixin({
    customClass: defaultCustomClasses,
    buttonsStyling: false,
    focusConfirm: false,
    iconColor: '#006c3a',
});

export interface ConfirmDialogOptions {
    title?: string;
    text: string;
    confirmButtonText?: string;
    cancelButtonText?: string;
    isDestructive?: boolean;
}

/**
 * Prompt the user for an explicit action confirmation (e.g. Delete, Publish, Logout).
 * Returns true if confirmed, false if cancelled.
 */
export async function confirmAction({
    title = 'Konfirmasi Tindakan',
    text,
    confirmButtonText = 'Ya, Lanjutkan',
    cancelButtonText = 'Batal',
    isDestructive = false,
}: ConfirmDialogOptions): Promise<boolean> {
    const result = await bapperidaSwal.fire({
        icon: isDestructive ? 'warning' : 'question',
        iconColor: isDestructive ? '#be123c' : '#006c3a',
        title,
        text,
        showCancelButton: true,
        confirmButtonText,
        cancelButtonText,
        reverseButtons: true,
        customClass: {
            ...defaultCustomClasses,
            confirmButton: isDestructive
                ? 'inline-flex items-center justify-center px-5 py-2.5 rounded-md font-semibold text-xs tracking-wide text-white bg-rose-700 hover:bg-rose-800 active:scale-[0.98] transition-all duration-150 shadow-xs mx-1 cursor-pointer outline-none focus:ring-2 focus:ring-rose-500 focus:ring-offset-2 font-sans'
                : defaultCustomClasses.confirmButton,
        },
    });

    return result.isConfirmed;
}

/**
 * Display a structured success alert.
 */
export function alertSuccess(title: string, text?: string) {
    return bapperidaSwal.fire({
        icon: 'success',
        iconColor: '#006c3a',
        title,
        text,
        confirmButtonText: 'Tutup',
    });
}

/**
 * Display an error alert.
 */
export function alertError(title: string, text?: string) {
    return bapperidaSwal.fire({
        icon: 'error',
        iconColor: '#be123c',
        title,
        text,
        confirmButtonText: 'Mengerti',
    });
}

/**
 * Display an informational alert.
 */
export function alertInfo(title: string, text?: string) {
    return bapperidaSwal.fire({
        icon: 'info',
        iconColor: '#024425',
        title,
        text,
        confirmButtonText: 'Tutup',
    });
}

export default bapperidaSwal;
