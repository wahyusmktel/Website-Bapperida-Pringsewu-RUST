<script setup lang="ts">
import { computed, onMounted, ref } from 'vue';
import { Head, router, useForm } from '@inertiajs/vue3';
import AdminLayout, { type BreadcrumbItem } from '@/layouts/AdminLayout.vue';
import { notify } from '@/lib/toast';
import { confirmAction } from '@/lib/swal';
import {
    UserCog,
    Plus,
    Pencil,
    Trash2,
    Save,
    Loader2,
    X,
    CheckCircle2,
    PauseCircle,
    MapPin,
    RefreshCw,
    FileSpreadsheet,
    KeyRound,
    Search,
} from 'lucide-vue-next';

interface UserItem {
    id: string;
    name: string;
    email: string;
    role: 'super_admin' | 'admin_kecamatan' | 'admin_pekon' | 'pengelola_sppg' | string;
    district_name: string | null;
    village_name: string | null;
    is_active: boolean;
    last_login_at: string | null;
}

interface VillageOption {
    code: string;
    name: string;
}

interface DistrictWithVillages {
    code: string;
    name: string;
    villages: VillageOption[];
}

interface Props {
    users: UserItem[];
    actorRole: string;
    actorDistrict?: string | null;
}

const props = defineProps<Props>();
const isSuperAdmin = computed(() => props.actorRole === 'super_admin');

const breadcrumbs: BreadcrumbItem[] = [
    { label: 'Admin', href: '/admin/dashboard' },
    { label: isSuperAdmin.value ? 'Sistem & Keamanan' : `Kecamatan ${props.actorDistrict || ''}` },
    { label: 'Manajemen Pengguna' },
];

const roleFilter = ref<string>('all');
const searchQuery = ref('');
const editingId = ref<string | null>(null);
const togglingId = ref<string | null>(null);
const allDistricts = ref<DistrictWithVillages[]>([]);
const resetTarget = ref<UserItem | null>(null);

onMounted(async () => {
    try {
        const res = await fetch('/api/wilayah/pringsewu/pekon');
        if (res.ok) {
            const data = await res.json();
            allDistricts.value = data.districts ?? [];
        }
    } catch {
        // ignore
    }
});

const form = useForm({
    name: '',
    email: '',
    password: '',
    role: 'admin_pekon',
    district_name: props.actorDistrict || 'Gadingrejo',
    village_name: '',
    is_active: true,
});

const bulkForm = useForm({
    target_role: isSuperAdmin.value ? 'admin_kecamatan' : 'admin_pekon',
    district_filter: isSuperAdmin.value ? 'all' : props.actorDistrict || 'Gadingrejo',
    default_password: 'Pringsewu2026!',
});

const resetForm = useForm({
    new_password: 'Pringsewu2026!',
});

const availableVillages = computed<VillageOption[]>(() => {
    const found = allDistricts.value.find((d) => d.name === form.district_name);
    return found?.villages ?? [];
});

const onDistrictChange = () => {
    form.village_name = availableVillages.value[0]?.name ?? '';
};

const filteredUsers = computed(() => {
    const q = searchQuery.value.trim().toLowerCase();
    return props.users.filter((u) => {
        if (roleFilter.value !== 'all' && u.role !== roleFilter.value) return false;
        if (!q) return true;
        return (
            u.name.toLowerCase().includes(q) ||
            u.email.toLowerCase().includes(q) ||
            (u.district_name || '').toLowerCase().includes(q) ||
            (u.village_name || '').toLowerCase().includes(q)
        );
    });
});

const roleBadge = (role: string) => {
    switch (role) {
        case 'super_admin':
            return { label: 'Super Admin BAPPERIDA', cls: 'bg-[#024425] text-white' };
        case 'admin_kecamatan':
            return { label: 'Admin Kecamatan', cls: 'bg-sky-700 text-white' };
        case 'admin_pekon':
            return { label: 'Admin Pekon / Kelurahan', cls: 'bg-amber-700 text-white' };
        case 'pengelola_sppg':
            return { label: 'Pengelola SPPG (MBG)', cls: 'bg-emerald-700 text-white' };
        default:
            return { label: role, cls: 'bg-slate-600 text-white' };
    }
};

const startEdit = (u: UserItem) => {
    editingId.value = u.id;
    form.name = u.name;
    form.email = u.email;
    form.password = '';
    form.role = u.role;
    form.district_name = u.district_name ?? props.actorDistrict ?? 'Gadingrejo';
    form.village_name = u.village_name ?? '';
    form.is_active = u.is_active;
    form.clearErrors();
    window.scrollTo({ top: 0, behavior: 'smooth' });
};

const cancelEdit = () => {
    editingId.value = null;
    form.reset();
    form.role = 'admin_pekon';
    form.district_name = props.actorDistrict || 'Gadingrejo';
    form.village_name = '';
    form.is_active = true;
    form.clearErrors();
};

const submitForm = () => {
    if (form.processing) return;
    const opts = {
        preserveScroll: true,
        onSuccess: () => {
            notify.success(
                editingId.value ? 'Akun Diperbarui' : 'Akun Pengguna Dibuat',
                'Data akun & hak akses wilayah berhasil disimpan.'
            );
            cancelEdit();
        },
        onError: (errors: Record<string, string>) => {
            notify.error('Gagal Menyimpan Akun', Object.values(errors)[0] || 'Periksa kembali isian formulir akun.');
        },
    };
    if (editingId.value) {
        form.put(`/admin/pengguna/${editingId.value}`, opts);
    } else {
        form.post('/admin/pengguna', opts);
    }
};

const submitBulkGenerate = async () => {
    if (bulkForm.processing) return;
    const labelRole =
        bulkForm.target_role === 'admin_kecamatan' ? 'Admin Kecamatan (9 Kecamatan)' : 'Admin Pekon / Kelurahan';
    const ok = await confirmAction({
        title: `Generate Massal ${labelRole}?`,
        text: `Akun baru yang belum terdaftar akan otomatis dibuat dengan kata sandi default "${bulkForm.default_password}". Akun yang sudah ada akan dilewati (aman).`,
        confirmButtonText: 'Ya, Generate Massal',
        cancelButtonText: 'Batal',
    });
    if (!ok) return;

    bulkForm.post('/admin/pengguna/generate-massal', {
        preserveScroll: true,
        onSuccess: () => {
            notify.success('Generate Massal Selesai', 'Akun wilayah berhasil dibuat dan siap diekspor ke Excel.');
        },
        onError: (errors: Record<string, string>) => {
            notify.error('Gagal Generate Massal', Object.values(errors)[0] || 'Periksa kembali password default.');
        },
    });
};

const openResetModal = (u: UserItem) => {
    resetTarget.value = u;
    resetForm.new_password = 'Pringsewu2026!';
    resetForm.clearErrors();
};

const submitResetPassword = () => {
    if (!resetTarget.value || resetForm.processing) return;
    resetForm.post(`/admin/pengguna/${resetTarget.value.id}/reset-password`, {
        preserveScroll: true,
        onSuccess: () => {
            notify.success('Password Direset', `Kata sandi "${resetTarget.value?.name}" berhasil diperbarui.`);
            resetTarget.value = null;
        },
        onError: (errors: Record<string, string>) => {
            notify.error('Gagal Reset', Object.values(errors)[0] || 'Kata sandi minimal 8 karakter.');
        },
    });
};

const handleToggle = (u: UserItem) => {
    if (togglingId.value) return;
    togglingId.value = u.id;
    router.patch(
        `/admin/pengguna/${u.id}/toggle`,
        {},
        {
            preserveScroll: true,
            onSuccess: () => notify.info('Status Akun Diperbarui', `Akun "${u.name}" diperbarui.`),
            onFinish: () => {
                togglingId.value = null;
            },
        }
    );
};

const handleDelete = async (u: UserItem) => {
    const ok = await confirmAction({
        title: 'Hapus Akun Pengguna?',
        text: `Akun "${u.name}" (${u.email}) tidak akan dapat login lagi ke sistem.`,
        confirmButtonText: 'Ya, Hapus',
        cancelButtonText: 'Batal',
        isDestructive: true,
    });
    if (!ok) return;
    router.delete(`/admin/pengguna/${u.id}`, {
        preserveScroll: true,
        onSuccess: () => {
            notify.success('Akun Dihapus', `Akun "${u.name}" berhasil dihapus.`);
            if (editingId.value === u.id) cancelEdit();
        },
    });
};
</script>

<template>
    <Head title="Manajemen Pengguna - Admin BAPPERIDA Kabupaten Pringsewu" />

    <AdminLayout title="Manajemen Pengguna" :breadcrumbs="breadcrumbs">
        <div class="space-y-6">
            <!-- Header & Export Excel -->
            <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                <div>
                    <h2 class="text-xl font-extrabold text-slate-900 tracking-tight">
                        {{
                            isSuperAdmin
                                ? 'Manajemen Akun Pengguna & Distribusi Wilayah'
                                : `Manajemen Akun Pekon & SPPG — Kecamatan ${actorDistrict || ''}`
                        }}
                    </h2>
                    <p class="text-xs sm:text-sm text-slate-500 mt-0.5">
                        {{
                            isSuperAdmin
                                ? 'Kelola akun Super Admin, Admin Kecamatan, Admin Pekon, Pengelola SPPG MBG, generate massal, reset sandi, & unduh Excel distribusi akun.'
                                : 'Kelola akun operator Admin Pekon & Pengelola Dapur SPPG di wilayah kecamatan Anda, termasuk generate massal akun Pekon & reset kata sandi.'
                        }}
                    </p>
                </div>

                <a
                    href="/admin/pengguna/export-excel"
                    class="inline-flex items-center justify-center gap-2 px-4 py-2.5 rounded-lg bg-[#006c3a] hover:bg-[#024425] text-white text-xs font-bold shadow-xs transition-colors shrink-0"
                >
                    <FileSpreadsheet class="w-4 h-4" />
                    <span>Export Excel Distribusi Akun</span>
                </a>
            </div>

            <!-- Panel Generate Massal Akun -->
            <section class="bg-emerald-50/70 rounded-xl border border-emerald-200 p-5 shadow-2xs space-y-4">
                <div class="flex items-start justify-between gap-3">
                    <div>
                        <h3 class="text-sm font-extrabold text-[#024425]">
                            {{
                                isSuperAdmin
                                    ? 'Generate Massal Akun Admin Kecamatan & Admin Pekon (Data Resmi Kemendagri)'
                                    : `Generate Massal Akun Admin Pekon — Kecamatan ${actorDistrict || ''}`
                            }}
                        </h3>
                        <p class="text-[11px] text-emerald-900/80 mt-0.5">
                            Otomatis membuat akun untuk seluruh wilayah yang belum terdaftar menggunakan kata sandi default acuan. Akun yang sudah ada tidak akan ditimpa.
                        </p>
                    </div>
                </div>

                <form @submit.prevent="submitBulkGenerate" class="grid grid-cols-1 md:grid-cols-4 gap-3 items-end">
                    <div v-if="isSuperAdmin">
                        <label class="block text-[11px] font-bold text-[#024425] mb-1">Role Target *</label>
                        <select v-model="bulkForm.target_role" class="w-full px-3 py-2 rounded-lg border border-emerald-300 bg-white text-xs font-semibold outline-none focus:border-[#024425]">
                            <option value="admin_kecamatan">Admin Kecamatan (9 Kecamatan)</option>
                            <option value="admin_pekon">Admin Pekon / Kelurahan (131 Pekon)</option>
                        </select>
                    </div>

                    <div v-if="isSuperAdmin && bulkForm.target_role === 'admin_pekon'">
                        <label class="block text-[11px] font-bold text-[#024425] mb-1">Cakupan Kecamatan</label>
                        <select v-model="bulkForm.district_filter" class="w-full px-3 py-2 rounded-lg border border-emerald-300 bg-white text-xs font-semibold outline-none focus:border-[#024425]">
                            <option value="all">Seluruh 9 Kecamatan (131 Pekon)</option>
                            <option v-for="d in allDistricts" :key="d.code" :value="d.name">Khusus Kec. {{ d.name }}</option>
                        </select>
                    </div>

                    <div :class="isSuperAdmin && bulkForm.target_role === 'admin_pekon' ? '' : 'md:col-span-2'">
                        <label class="block text-[11px] font-bold text-[#024425] mb-1">Password Default Hasil Generate *</label>
                        <input
                            v-model="bulkForm.default_password"
                            type="text"
                            required
                            minlength="8"
                            placeholder="Minimal 8 karakter..."
                            class="w-full px-3 py-2 rounded-lg border border-emerald-300 bg-white text-xs font-mono font-bold text-[#024425] outline-none focus:border-[#024425]"
                        />
                    </div>

                    <div>
                        <button
                            type="submit"
                            :disabled="bulkForm.processing"
                            class="w-full inline-flex items-center justify-center gap-1.5 px-4 py-2 rounded-lg bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold cursor-pointer transition-colors disabled:opacity-60"
                        >
                            <Loader2 v-if="bulkForm.processing" class="w-3.5 h-3.5 animate-spin" />
                            <RefreshCw v-else class="w-3.5 h-3.5" />
                            <span>{{ bulkForm.processing ? 'Memproses...' : 'Generate Massal' }}</span>
                        </button>
                    </div>
                </form>
            </section>

            <!-- Form Tambah / Edit Akun Individual -->
            <section class="bg-white rounded-xl border border-slate-200/90 shadow-2xs p-5 sm:p-6">
                <div class="flex items-center justify-between pb-3 mb-5 border-b border-slate-100">
                    <h3 class="text-sm font-bold text-[#024425] flex items-center gap-2">
                        <Pencil v-if="editingId" class="w-4 h-4 text-[#006c3a]" />
                        <Plus v-else class="w-4 h-4 text-[#006c3a]" />
                        <span>{{ editingId ? 'Ubah Data Akun Pengguna' : 'Buat Akun Pengguna Baru (Individual)' }}</span>
                    </h3>
                    <button v-if="editingId" type="button" class="text-xs font-semibold text-slate-500 hover:text-slate-800 cursor-pointer" @click="cancelEdit">
                        <X class="w-3.5 h-3.5 inline" /> Batal
                    </button>
                </div>

                <form @submit.prevent="submitForm" class="grid grid-cols-1 md:grid-cols-2 gap-4">
                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">Nama Lengkap / Nama Unit *</label>
                        <input v-model="form.name" type="text" required placeholder="Contoh: Pengelola SPPG Wonodadi" class="w-full px-3 py-2.5 rounded-lg border border-slate-300 text-xs font-semibold outline-none focus:border-[#006c3a]" />
                    </div>
                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">Alamat Email Login *</label>
                        <input v-model="form.email" type="email" required placeholder="nama@pringsewukab.go.id" class="w-full px-3 py-2.5 rounded-lg border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                    </div>

                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">
                            Kata Sandi {{ editingId ? '(Kosongkan jika tidak diubah)' : '* (Min. 8 karakter)' }}
                        </label>
                        <input v-model="form.password" type="password" :required="!editingId" placeholder="Minimal 8 karakter..." class="w-full px-3 py-2.5 rounded-lg border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                    </div>
                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">Role / Tingkatan Akses *</label>
                        <select v-model="form.role" class="w-full px-3 py-2.5 rounded-lg border border-slate-300 bg-white text-xs font-semibold outline-none focus:border-[#006c3a]">
                            <option value="admin_pekon">Admin Pekon / Kelurahan (Pengaju Usulan Pekon)</option>
                            <option value="pengelola_sppg">Pengelola Dapur SPPG / MBG (Self-Asesmen)</option>
                            <option v-if="isSuperAdmin" value="admin_kecamatan">Admin Kecamatan (Verifikator Musrenbang &amp; Audit SPPG)</option>
                            <option v-if="isSuperAdmin" value="super_admin">Super Admin BAPPERIDA (Akses Penuh)</option>
                        </select>
                    </div>

                    <!-- Cascading Kecamatan -> Pekon/Kelurahan -->
                    <div v-if="form.role !== 'super_admin'">
                        <label class="block text-xs font-bold text-slate-700 mb-1">Wilayah Kecamatan *</label>
                        <select
                            v-model="form.district_name"
                            :disabled="!isSuperAdmin"
                            class="w-full px-3 py-2.5 rounded-lg border border-slate-300 bg-white disabled:bg-slate-100 text-xs font-semibold outline-none focus:border-[#006c3a]"
                            @change="onDistrictChange"
                        >
                            <option v-for="d in allDistricts" :key="d.code" :value="d.name">Kecamatan {{ d.name }}</option>
                        </select>
                    </div>
                    <div v-if="form.role === 'admin_pekon' || form.role === 'pengelola_sppg'">
                        <label class="block text-xs font-bold text-slate-700 mb-1">Wilayah Pekon / Kelurahan *</label>
                        <select
                            v-model="form.village_name"
                            required
                            class="w-full px-3 py-2.5 rounded-lg border border-slate-300 bg-white text-xs font-semibold outline-none focus:border-[#006c3a]"
                        >
                            <option value="" disabled>— Pilih Pekon / Kelurahan —</option>
                            <option v-for="v in availableVillages" :key="v.code" :value="v.name">{{ v.name }}</option>
                        </select>
                    </div>

                    <div class="md:col-span-2 flex items-center justify-between gap-3 pt-2 border-t border-slate-100">
                        <label class="flex items-center gap-2 text-xs font-semibold text-slate-700 cursor-pointer">
                            <input v-model="form.is_active" type="checkbox" class="w-4 h-4 accent-[#024425]" />
                            <span>Akun Aktif (Dapat Login)</span>
                        </label>
                        <button type="submit" :disabled="form.processing" class="nav-gloss inline-flex items-center gap-1.5 px-5 py-2.5 rounded-lg bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold cursor-pointer">
                            <Loader2 v-if="form.processing" class="w-3.5 h-3.5 animate-spin" />
                            <Save v-else class="w-3.5 h-3.5" />
                            <span>{{ editingId ? 'Simpan Perubahan Akun' : 'Buat Akun Pengguna' }}</span>
                        </button>
                    </div>
                </form>
            </section>

            <!-- Daftar Pengguna -->
            <section class="bg-white rounded-xl border border-slate-200/90 shadow-2xs overflow-hidden">
                <div class="px-5 py-3.5 border-b border-slate-100 flex flex-col lg:flex-row lg:items-center justify-between gap-3">
                    <h3 class="text-xs font-extrabold uppercase tracking-wider text-[#024425] flex items-center gap-1.5">
                        <UserCog class="w-4 h-4 text-[#006c3a]" />
                        <span>Daftar Akun Terdaftar ({{ filteredUsers.length }})</span>
                    </h3>

                    <div class="flex flex-wrap items-center gap-2">
                        <div class="relative">
                            <Search class="w-3.5 h-3.5 text-slate-400 absolute left-2.5 top-1/2 -translate-y-1/2" />
                            <input
                                v-model="searchQuery"
                                type="text"
                                placeholder="Cari nama, email, pekon..."
                                class="pl-8 pr-3 py-1.5 rounded-lg border border-slate-200 text-xs outline-none focus:border-[#006c3a]"
                            />
                        </div>
                        <button type="button" :class="[roleFilter === 'all' ? 'bg-[#024425] text-white' : 'bg-slate-100 text-slate-700', 'px-2.5 py-1 rounded-md text-[11px] font-bold cursor-pointer']" @click="roleFilter = 'all'">
                            Semua ({{ users.length }})
                        </button>
                        <button v-if="isSuperAdmin" type="button" :class="[roleFilter === 'super_admin' ? 'bg-[#024425] text-white' : 'bg-slate-100 text-slate-700', 'px-2.5 py-1 rounded-md text-[11px] font-bold cursor-pointer']" @click="roleFilter = 'super_admin'">
                            Super Admin
                        </button>
                        <button v-if="isSuperAdmin" type="button" :class="[roleFilter === 'admin_kecamatan' ? 'bg-[#024425] text-white' : 'bg-slate-100 text-slate-700', 'px-2.5 py-1 rounded-md text-[11px] font-bold cursor-pointer']" @click="roleFilter = 'admin_kecamatan'">
                            Admin Kecamatan
                        </button>
                        <button type="button" :class="[roleFilter === 'admin_pekon' ? 'bg-[#024425] text-white' : 'bg-slate-100 text-slate-700', 'px-2.5 py-1 rounded-md text-[11px] font-bold cursor-pointer']" @click="roleFilter = 'admin_pekon'">
                            Admin Pekon
                        </button>
                        <button type="button" :class="[roleFilter === 'pengelola_sppg' ? 'bg-[#024425] text-white' : 'bg-slate-100 text-slate-700', 'px-2.5 py-1 rounded-md text-[11px] font-bold cursor-pointer']" @click="roleFilter = 'pengelola_sppg'">
                            Pengelola SPPG
                        </button>
                    </div>
                </div>

                <ul class="divide-y divide-slate-100">
                    <li v-for="u in filteredUsers" :key="u.id" class="px-5 py-3.5 flex flex-col sm:flex-row sm:items-center justify-between gap-3 hover:bg-slate-50/70">
                        <div class="space-y-1 min-w-0">
                            <div class="flex flex-wrap items-center gap-1.5">
                                <span class="px-2 py-0.5 rounded-xs text-[10px] font-bold uppercase" :class="roleBadge(u.role).cls">
                                    {{ roleBadge(u.role).label }}
                                </span>
                                <span v-if="u.district_name" class="inline-flex items-center gap-1 px-2 py-0.5 rounded-xs bg-slate-100 text-slate-700 text-[10px] font-bold">
                                    <MapPin class="w-2.5 h-2.5 text-[#006c3a]" />
                                    {{ u.village_name ? `${u.village_name}, ` : '' }}Kec. {{ u.district_name }}
                                </span>
                                <span :class="[u.is_active ? 'bg-emerald-50 text-[#024425] border-emerald-200' : 'bg-slate-100 text-slate-500 border-slate-200', 'inline-flex items-center gap-1 px-2 py-0.5 rounded-xs text-[10px] font-bold border']">
                                    <CheckCircle2 v-if="u.is_active" class="w-2.5 h-2.5 text-[#006c3a]" />
                                    <PauseCircle v-else class="w-2.5 h-2.5" />
                                    <span>{{ u.is_active ? 'Aktif' : 'Nonaktif' }}</span>
                                </span>
                            </div>
                            <h4 class="text-xs sm:text-sm font-bold text-slate-900">{{ u.name }}</h4>
                            <p class="text-[11px] text-slate-500 font-mono">{{ u.email }}</p>
                        </div>

                        <div class="flex flex-wrap items-center gap-1.5 shrink-0 self-end sm:self-center">
                            <button
                                type="button"
                                title="Reset Kata Sandi & Buka Kunci Akun"
                                class="inline-flex items-center gap-1 px-2.5 py-1.5 rounded-md text-[11px] font-bold border border-amber-200 bg-amber-50 hover:bg-amber-100 text-amber-800 cursor-pointer"
                                @click="openResetModal(u)"
                            >
                                <KeyRound class="w-3.5 h-3.5" />
                                <span>Reset Sandi</span>
                            </button>
                            <button type="button" :disabled="togglingId === u.id" class="px-2.5 py-1.5 rounded-md text-[11px] font-semibold border border-slate-200 bg-white hover:bg-slate-100 cursor-pointer" @click="handleToggle(u)">
                                {{ u.is_active ? 'Nonaktifkan' : 'Aktifkan' }}
                            </button>
                            <button type="button" title="Ubah Akun" class="p-1.5 rounded-md border border-slate-200 bg-white hover:bg-emerald-50 text-slate-600 hover:text-[#024425] cursor-pointer" @click="startEdit(u)">
                                <Pencil class="w-3.5 h-3.5" />
                            </button>
                            <button
                                v-if="isSuperAdmin"
                                type="button"
                                title="Hapus Akun"
                                class="p-1.5 rounded-md border border-rose-200 bg-white hover:bg-rose-50 text-rose-600 cursor-pointer"
                                @click="handleDelete(u)"
                            >
                                <Trash2 class="w-3.5 h-3.5" />
                            </button>
                        </div>
                    </li>
                    <li v-if="filteredUsers.length === 0" class="px-5 py-10 text-center text-xs text-slate-400">
                        Tidak ada akun yang cocok dengan filter pencarian.
                    </li>
                </ul>
            </section>
        </div>

        <!-- Modal Reset Password -->
        <Teleport to="body">
            <div v-if="resetTarget" class="fixed inset-0 z-[110] bg-slate-950/75 backdrop-blur-xs flex items-center justify-center p-4">
                <form @submit.prevent="submitResetPassword" class="bg-white rounded-xl border border-slate-200 shadow-2xl w-full max-w-md overflow-hidden">
                    <div class="px-5 py-4 bg-[#024425] text-white flex items-center justify-between">
                        <div>
                            <h3 class="text-sm font-extrabold">Reset Kata Sandi Pengguna</h3>
                            <p class="text-[11px] text-emerald-200 truncate">{{ resetTarget.name }} ({{ resetTarget.email }})</p>
                        </div>
                        <button type="button" class="p-1 text-white/80 hover:text-white cursor-pointer" @click="resetTarget = null">
                            <X class="w-4 h-4" />
                        </button>
                    </div>
                    <div class="p-5 space-y-3 text-xs">
                        <p class="text-slate-600">
                            Tindakan ini akan mengganti kata sandi akun dan sekaligus membuka kunci (unlock) jika akun sebelumnya terkunci akibat gagal login.
                        </p>
                        <div>
                            <label class="block font-bold text-slate-700 mb-1">Kata Sandi Baru (Min. 8 karakter) *</label>
                            <input
                                v-model="resetForm.new_password"
                                type="text"
                                required
                                minlength="8"
                                class="w-full px-3 py-2.5 rounded-lg border border-slate-300 font-mono font-bold text-[#024425] outline-none focus:border-[#006c3a]"
                            />
                        </div>
                    </div>
                    <div class="px-5 py-3.5 bg-slate-50 border-t border-slate-200 flex justify-end gap-2">
                        <button type="button" class="px-4 py-2 rounded-lg border border-slate-300 bg-white text-xs font-bold text-slate-700 cursor-pointer" @click="resetTarget = null">Batal</button>
                        <button type="submit" :disabled="resetForm.processing" class="px-4 py-2 rounded-lg bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold cursor-pointer">
                            {{ resetForm.processing ? 'Mereset...' : 'Simpan Sandi Baru' }}
                        </button>
                    </div>
                </form>
            </div>
        </Teleport>
    </AdminLayout>
</template>
