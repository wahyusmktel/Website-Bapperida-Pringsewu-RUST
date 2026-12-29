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
    ShieldCheck,
    MapPin,
} from 'lucide-vue-next';

interface UserItem {
    id: string;
    name: string;
    email: string;
    role: 'super_admin' | 'admin_kecamatan' | 'admin_pekon' | string;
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
}

const props = defineProps<Props>();

const breadcrumbs: BreadcrumbItem[] = [
    { label: 'Admin', href: '/admin/dashboard' },
    { label: 'Sistem & Keamanan' },
    { label: 'Manajemen Pengguna (RBAC)' },
];

const roleFilter = ref<string>('all');
const editingId = ref<string | null>(null);
const togglingId = ref<string | null>(null);
const allDistricts = ref<DistrictWithVillages[]>([]);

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
    district_name: 'Gadingrejo',
    village_name: '',
    is_active: true,
});

const availableVillages = computed<VillageOption[]>(() => {
    const found = allDistricts.value.find((d) => d.name === form.district_name);
    return found?.villages ?? [];
});

const onDistrictChange = () => {
    form.village_name = availableVillages.value[0]?.name ?? '';
};

const filteredUsers = computed(() => {
    if (roleFilter.value === 'all') return props.users;
    return props.users.filter((u) => u.role === roleFilter.value);
});

const roleBadge = (role: string) => {
    switch (role) {
        case 'super_admin':
            return { label: 'Super Admin BAPPERIDA', cls: 'bg-[#024425] text-white' };
        case 'admin_kecamatan':
            return { label: 'Admin Kecamatan', cls: 'bg-sky-700 text-white' };
        case 'admin_pekon':
            return { label: 'Admin Pekon / Kelurahan', cls: 'bg-amber-700 text-white' };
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
    form.district_name = u.district_name ?? 'Gadingrejo';
    form.village_name = u.village_name ?? '';
    form.is_active = u.is_active;
    form.clearErrors();
    window.scrollTo({ top: 0, behavior: 'smooth' });
};

const cancelEdit = () => {
    editingId.value = null;
    form.reset();
    form.role = 'admin_pekon';
    form.district_name = 'Gadingrejo';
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

    <AdminLayout title="Manajemen Pengguna (RBAC)" :breadcrumbs="breadcrumbs">
        <div class="space-y-6">
            <div>
                <h2 class="text-xl font-extrabold text-slate-900 tracking-tight">
                    Manajemen Akun Admin Pekon, Kecamatan &amp; BAPPERIDA
                </h2>
                <p class="text-xs sm:text-sm text-slate-500 mt-0.5">
                    Kelola akun operator tingkat Pekon/Kelurahan dan verifikator tingkat Kecamatan untuk pengajuan &amp; review berjenjang E-Musrenbang.
                </p>
            </div>

            <!-- Form Tambah / Edit Akun (2 Kolom Rapih) -->
            <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 sm:p-6">
                <div class="flex items-center justify-between pb-3 mb-5 border-b border-slate-100">
                    <h3 class="text-sm font-bold text-[#024425] flex items-center gap-2">
                        <Pencil v-if="editingId" class="w-4 h-4 text-[#006c3a]" />
                        <Plus v-else class="w-4 h-4 text-[#006c3a]" />
                        <span>{{ editingId ? 'Ubah Data Akun Pengguna' : 'Buat Akun Admin Pekon / Kecamatan / Superadmin Baru' }}</span>
                    </h3>
                    <button v-if="editingId" type="button" class="text-xs font-semibold text-slate-500 hover:text-slate-800 cursor-pointer" @click="cancelEdit">
                        <X class="w-3.5 h-3.5 inline" /> Batal
                    </button>
                </div>

                <form @submit.prevent="submitForm" class="grid grid-cols-1 md:grid-cols-2 gap-4">
                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">Nama Lengkap / Nama Unit *</label>
                        <input v-model="form.name" type="text" required placeholder="Contoh: Operator Pekon Wonodadi" class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs font-semibold outline-none focus:border-[#006c3a]" />
                    </div>
                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">Alamat Email Login *</label>
                        <input v-model="form.email" type="email" required placeholder="pekon.nama@pringsewukab.go.id" class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                    </div>

                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">
                            Kata Sandi {{ editingId ? '(Kosongkan jika tidak diubah)' : '* (Min. 8 karakter)' }}
                        </label>
                        <input v-model="form.password" type="password" :required="!editingId" placeholder="Minimal 8 karakter kombinasi..." class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                    </div>
                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">Role / Tingkatan Akses *</label>
                        <select v-model="form.role" class="w-full px-3 py-2.5 rounded-md border border-slate-300 bg-white text-xs font-semibold outline-none focus:border-[#006c3a]">
                            <option value="admin_pekon">Admin Pekon / Kelurahan (Pengaju Usulan Pekon)</option>
                            <option value="admin_kecamatan">Admin Kecamatan (Verifikator &amp; Pengaju Kecamatan)</option>
                            <option value="super_admin">Super Admin BAPPERIDA (Akses Penuh)</option>
                        </select>
                    </div>

                    <!-- Cascading Kecamatan -> Pekon/Kelurahan -->
                    <div v-if="form.role !== 'super_admin'">
                        <label class="block text-xs font-bold text-slate-700 mb-1">Wilayah Kecamatan *</label>
                        <select
                            v-model="form.district_name"
                            class="w-full px-3 py-2.5 rounded-md border border-slate-300 bg-white text-xs font-semibold outline-none focus:border-[#006c3a]"
                            @change="onDistrictChange"
                        >
                            <option v-for="d in allDistricts" :key="d.code" :value="d.name">Kecamatan {{ d.name }}</option>
                        </select>
                    </div>
                    <div v-if="form.role === 'admin_pekon'">
                        <label class="block text-xs font-bold text-slate-700 mb-1">Wilayah Pekon / Kelurahan * (131 Pekon Resmi)</label>
                        <select
                            v-model="form.village_name"
                            required
                            class="w-full px-3 py-2.5 rounded-md border border-slate-300 bg-white text-xs font-semibold outline-none focus:border-[#006c3a]"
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
                        <button type="submit" :disabled="form.processing" class="nav-gloss inline-flex items-center gap-1.5 px-5 py-2.5 rounded-md bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold cursor-pointer">
                            <Loader2 v-if="form.processing" class="w-3.5 h-3.5 animate-spin" />
                            <Save v-else class="w-3.5 h-3.5" />
                            <span>{{ editingId ? 'Simpan Perubahan Akun' : 'Buat Akun Pengguna' }}</span>
                        </button>
                    </div>
                </form>
            </section>

            <!-- Daftar Pengguna -->
            <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden">
                <div class="px-5 py-3.5 border-b border-slate-100 flex flex-wrap items-center justify-between gap-2">
                    <h3 class="text-xs font-extrabold uppercase tracking-wider text-[#024425] flex items-center gap-1.5">
                        <UserCog class="w-4 h-4 text-[#006c3a]" />
                        <span>Daftar Akun Terdaftar ({{ filteredUsers.length }})</span>
                    </h3>
                    <div class="flex flex-wrap items-center gap-1.5">
                        <button type="button" :class="[roleFilter === 'all' ? 'bg-[#024425] text-white' : 'bg-slate-100 text-slate-700', 'px-2.5 py-1 rounded-xs text-[11px] font-bold cursor-pointer']" @click="roleFilter = 'all'">
                            Semua ({{ users.length }})
                        </button>
                        <button type="button" :class="[roleFilter === 'super_admin' ? 'bg-[#024425] text-white' : 'bg-slate-100 text-slate-700', 'px-2.5 py-1 rounded-xs text-[11px] font-bold cursor-pointer']" @click="roleFilter = 'super_admin'">
                            Super Admin
                        </button>
                        <button type="button" :class="[roleFilter === 'admin_kecamatan' ? 'bg-[#024425] text-white' : 'bg-slate-100 text-slate-700', 'px-2.5 py-1 rounded-xs text-[11px] font-bold cursor-pointer']" @click="roleFilter = 'admin_kecamatan'">
                            Admin Kecamatan
                        </button>
                        <button type="button" :class="[roleFilter === 'admin_pekon' ? 'bg-[#024425] text-white' : 'bg-slate-100 text-slate-700', 'px-2.5 py-1 rounded-xs text-[11px] font-bold cursor-pointer']" @click="roleFilter = 'admin_pekon'">
                            Admin Pekon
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

                        <div class="flex items-center gap-1.5 shrink-0 self-end sm:self-center">
                            <button type="button" :disabled="togglingId === u.id" class="px-2.5 py-1.5 rounded-xs text-[11px] font-semibold border border-slate-200 bg-white hover:bg-slate-100 cursor-pointer" @click="handleToggle(u)">
                                {{ u.is_active ? 'Nonaktifkan' : 'Aktifkan' }}
                            </button>
                            <button type="button" class="p-1.5 rounded-xs border border-slate-200 bg-white hover:bg-emerald-50 text-slate-600 hover:text-[#024425] cursor-pointer" @click="startEdit(u)">
                                <Pencil class="w-3.5 h-3.5" />
                            </button>
                            <button type="button" class="p-1.5 rounded-xs border border-slate-200 bg-white hover:bg-rose-50 text-slate-600 hover:text-rose-700 cursor-pointer" @click="handleDelete(u)">
                                <Trash2 class="w-3.5 h-3.5" />
                            </button>
                        </div>
                    </li>
                </ul>
            </section>
        </div>
    </AdminLayout>
</template>
