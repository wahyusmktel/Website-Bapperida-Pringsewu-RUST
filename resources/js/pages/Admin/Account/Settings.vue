<script setup lang="ts">
import { Head, Link, useForm } from '@inertiajs/vue3';
import AdminLayout, { type BreadcrumbItem } from '@/layouts/AdminLayout.vue';
import { notify } from '@/lib/toast';
import { KeyRound, ShieldCheck, Save, Loader2, User, Lock } from 'lucide-vue-next';

interface AccountUser {
    id: string;
    name: string;
    email: string;
    role: string;
    last_login_at?: string | null;
    last_login_ip?: string | null;
}

defineProps<{
    account: AccountUser;
}>();

const breadcrumbs: BreadcrumbItem[] = [
    { label: 'Dashboard', href: '/admin/dashboard' },
    { label: 'Pengaturan Akun' },
];

const form = useForm({
    current_password: '',
    new_password: '',
    new_password_confirmation: '',
});

const submitPassword = () => {
    if (form.processing) return;
    if (form.new_password !== form.new_password_confirmation) {
        notify.warning('Konfirmasi Tidak Cocok', 'Kata sandi baru dan konfirmasi harus sama.');
        return;
    }
    form.post('/admin/pengaturan-akun/password', {
        preserveScroll: true,
        onSuccess: () => {
            form.reset();
            notify.success('Kata Sandi Diperbarui', 'Gunakan kata sandi baru pada sesi login berikutnya.');
        },
        onError: (errs: Record<string, string>) => {
            notify.error('Gagal Mengubah Sandi', Object.values(errs)[0] || 'Periksa kembali kata sandi saat ini.');
        },
    });
};
</script>

<template>
    <Head title="Pengaturan Akun - BAPPERIDA Kabupaten Pringsewu" />

    <AdminLayout title="Pengaturan Akun" :breadcrumbs="breadcrumbs">
        <div class="max-w-3xl space-y-6">
            <div class="flex items-center justify-between gap-3">
                <div>
                    <h1 class="text-xl font-extrabold text-slate-900">Pengaturan Keamanan Akun</h1>
                    <p class="text-xs text-slate-500 mt-0.5">Kelola kata sandi dan pantau keamanan sesi login ISO akun Anda.</p>
                </div>
                <Link
                    href="/admin/profil"
                    class="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-lg border border-slate-200 bg-white hover:bg-slate-50 text-xs font-bold text-slate-700"
                >
                    <User class="w-3.5 h-3.5 text-[#006c3a]" />
                    <span>Kembali ke Profil</span>
                </Link>
            </div>

            <!-- Info Keamanan Sesi -->
            <section class="bg-emerald-50/70 rounded-xl border border-emerald-200 p-5 flex items-start gap-3.5">
                <div class="w-10 h-10 rounded-lg bg-[#024425] text-white flex items-center justify-center shrink-0">
                    <ShieldCheck class="w-5 h-5" />
                </div>
                <div class="text-xs space-y-1">
                    <h2 class="font-extrabold text-[#024425]">Status Keamanan Akun ({{ account.email }})</h2>
                    <p class="text-emerald-900/80">
                        Login terakhir:
                        <strong class="font-mono">{{ account.last_login_at ? account.last_login_at.slice(0, 19).replace('T', ' ') : 'Sesi aktif saat ini' }}</strong>
                        <span v-if="account.last_login_ip"> • IP: <strong class="font-mono">{{ account.last_login_ip }}</strong></span>
                    </p>
                    <p class="text-[11px] text-emerald-800/80">
                        Akun dilindungi CAPTCHA Kriptografi, Rate Limiting, Account Lockout otomatis, dan pencatatan Audit Trail ISO.
                    </p>
                </div>
            </section>

            <!-- Form Ubah Kata Sandi -->
            <section class="bg-white rounded-xl border border-slate-200 shadow-xs p-5 sm:p-6">
                <h2 class="text-sm font-extrabold text-[#024425] flex items-center gap-2 pb-3 mb-5 border-b border-slate-100">
                    <KeyRound class="w-4 h-4 text-[#006c3a]" />
                    <span>Ubah Kata Sandi Login</span>
                </h2>

                <form @submit.prevent="submitPassword" class="space-y-4 text-xs">
                    <div>
                        <label class="block font-bold text-slate-700 mb-1">Kata Sandi Saat Ini *</label>
                        <div class="relative">
                            <Lock class="w-3.5 h-3.5 text-slate-400 absolute left-3 top-1/2 -translate-y-1/2" />
                            <input
                                v-model="form.current_password"
                                type="password"
                                required
                                placeholder="Masukkan kata sandi Anda saat ini..."
                                class="w-full pl-9 pr-3 py-2.5 rounded-lg border border-slate-300 outline-none focus:border-[#006c3a]"
                            />
                        </div>
                    </div>

                    <div class="grid grid-cols-1 sm:grid-cols-2 gap-4">
                        <div>
                            <label class="block font-bold text-slate-700 mb-1">Kata Sandi Baru (Min. 8 karakter) *</label>
                            <input
                                v-model="form.new_password"
                                type="password"
                                required
                                minlength="8"
                                placeholder="Kombinasi huruf, angka, simbol..."
                                class="w-full px-3 py-2.5 rounded-lg border border-slate-300 outline-none focus:border-[#006c3a]"
                            />
                        </div>
                        <div>
                            <label class="block font-bold text-slate-700 mb-1">Konfirmasi Kata Sandi Baru *</label>
                            <input
                                v-model="form.new_password_confirmation"
                                type="password"
                                required
                                minlength="8"
                                placeholder="Ulangi kata sandi baru..."
                                class="w-full px-3 py-2.5 rounded-lg border border-slate-300 outline-none focus:border-[#006c3a]"
                            />
                        </div>
                    </div>

                    <div class="pt-3 border-t border-slate-100 flex justify-end">
                        <button
                            type="submit"
                            :disabled="form.processing"
                            class="nav-gloss inline-flex items-center gap-1.5 px-5 py-2.5 rounded-lg bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold cursor-pointer"
                        >
                            <Loader2 v-if="form.processing" class="w-3.5 h-3.5 animate-spin" />
                            <Save v-else class="w-3.5 h-3.5" />
                            <span>{{ form.processing ? 'Memperbarui...' : 'Perbarui Kata Sandi' }}</span>
                        </button>
                    </div>
                </form>
            </section>
        </div>
    </AdminLayout>
</template>
