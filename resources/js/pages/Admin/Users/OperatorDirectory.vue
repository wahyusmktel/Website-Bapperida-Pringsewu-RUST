<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { Head } from '@inertiajs/vue3';
import AdminLayout, { type BreadcrumbItem } from '@/layouts/AdminLayout.vue';
import {
    Users,
    FileSpreadsheet,
    Search,
    Phone,
    CheckCircle2,
    AlertCircle,
    MapPin,
    Mail,
    ChevronLeft,
    ChevronRight,
    ExternalLink,
} from 'lucide-vue-next';

interface OperatorItem {
    id: string;
    name: string;
    email: string;
    role: 'admin_kecamatan' | 'admin_pekon' | 'pengelola_sppg' | string;
    district_name?: string | null;
    village_name?: string | null;
    phone?: string | null;
    position_title?: string | null;
    avatar_path?: string | null;
    is_active: boolean;
    last_login_label: string;
}

const props = defineProps<{
    operators: OperatorItem[];
    stats: {
        total: number;
        phone_complete: number;
        phone_missing: number;
        kecamatan_count: number;
        pekon_count: number;
        sppg_count: number;
    };
    actorRole: string;
    actorDistrict?: string | null;
}>();

const isSuperAdmin = computed(() => props.actorRole === 'super_admin');

const breadcrumbs: BreadcrumbItem[] = [
    { label: 'Dashboard', href: '/admin/dashboard' },
    { label: isSuperAdmin.value ? 'Sistem & Keamanan' : `Kecamatan ${props.actorDistrict || ''}` },
    { label: 'Identitas Operator & Kontak' },
];

const searchQuery = ref('');
const roleFilter = ref<string>('all');
const phoneFilter = ref<'all' | 'complete' | 'missing'>('all');
const currentPage = ref(1);
const perPage = 10;

const filteredOperators = computed(() => {
    const q = searchQuery.value.trim().toLowerCase();
    return props.operators.filter((op) => {
        if (roleFilter.value !== 'all' && op.role !== roleFilter.value) return false;
        const hasPhone = Boolean(op.phone && op.phone.trim().length > 0);
        if (phoneFilter.value === 'complete' && !hasPhone) return false;
        if (phoneFilter.value === 'missing' && hasPhone) return false;
        if (!q) return true;
        return (
            op.name.toLowerCase().includes(q) ||
            op.email.toLowerCase().includes(q) ||
            (op.phone || '').toLowerCase().includes(q) ||
            (op.position_title || '').toLowerCase().includes(q) ||
            (op.district_name || '').toLowerCase().includes(q) ||
            (op.village_name || '').toLowerCase().includes(q)
        );
    });
});

watch([searchQuery, roleFilter, phoneFilter], () => {
    currentPage.value = 1;
});

const totalPages = computed(() => Math.max(1, Math.ceil(filteredOperators.value.length / perPage)));

const paginatedOperators = computed(() => {
    const start = (currentPage.value - 1) * perPage;
    return filteredOperators.value.slice(start, start + perPage);
});

const startRowNum = computed(() =>
    filteredOperators.value.length === 0 ? 0 : (currentPage.value - 1) * perPage + 1
);
const endRowNum = computed(() =>
    Math.min(currentPage.value * perPage, filteredOperators.value.length)
);

const visiblePages = computed(() => {
    const total = totalPages.value;
    const cur = currentPage.value;
    const pages: number[] = [];
    const start = Math.max(1, cur - 2);
    const end = Math.min(total, cur + 2);
    for (let i = start; i <= end; i++) pages.push(i);
    return pages;
});

const completionPct = computed(() =>
    props.stats.total > 0 ? Math.round((props.stats.phone_complete / props.stats.total) * 100) : 0
);

const roleBadge = (role: string) => {
    switch (role) {
        case 'admin_kecamatan':
            return { label: 'Admin Kecamatan', cls: 'bg-sky-700 text-white' };
        case 'admin_pekon':
            return { label: 'Admin Pekon', cls: 'bg-amber-700 text-white' };
        case 'pengelola_sppg':
            return { label: 'Pengelola SPPG', cls: 'bg-[#006c3a] text-white' };
        default:
            return { label: role, cls: 'bg-slate-600 text-white' };
    }
};

const toWhatsappUrl = (rawPhone: string): string => {
    let digits = rawPhone.replace(/\D/g, '');
    if (digits.startsWith('0')) {
        digits = '62' + digits.slice(1);
    } else if (!digits.startsWith('62') && digits.length >= 9) {
        digits = '62' + digits;
    }
    return `https://wa.me/${digits}`;
};

const initials = (name: string) =>
    name
        .split(/\s+/)
        .slice(0, 2)
        .map((p) => p[0]?.toUpperCase() || '')
        .join('') || 'OP';
</script>

<template>
    <Head title="Identitas Operator & Kontak - BAPPERIDA Kabupaten Pringsewu" />

    <AdminLayout title="Identitas Operator & Kontak" :breadcrumbs="breadcrumbs">
        <div class="space-y-6">
            <!-- Header -->
            <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                <div>
                    <span class="text-[11px] font-extrabold uppercase tracking-wider text-[#006c3a]">
                        {{
                            isSuperAdmin
                                ? 'Pendataan & Monitoring Kontak Lintas Wilayah'
                                : `Monitoring Identitas Pekon & SPPG • Kecamatan ${actorDistrict || ''}`
                        }}
                    </span>
                    <h1 class="text-xl font-extrabold text-slate-900 tracking-tight">
                        {{
                            isSuperAdmin
                                ? 'Daftar Identitas Operator & Pengelola SPPG'
                                : `Identitas Operator Pekon & Pengelola SPPG — Kec. ${actorDistrict || ''}`
                        }}
                    </h1>
                    <p class="text-xs text-slate-500 mt-0.5">
                        {{
                            isSuperAdmin
                                ? 'Pantau nama, email, dan kelengkapan nomor WhatsApp aktif untuk seluruh Admin Kecamatan, Admin Pekon, dan Pengelola SPPG.'
                                : 'Pantau nama, email, dan kelengkapan nomor WhatsApp aktif seluruh operator Admin Pekon & Pengelola Dapur SPPG di wilayah kecamatan Anda.'
                        }}
                    </p>
                </div>

                <a
                    href="/admin/identitas-operator/export-excel"
                    class="inline-flex items-center justify-center gap-2 px-4 py-2.5 rounded-lg bg-[#006c3a] hover:bg-[#024425] text-white text-xs font-bold shadow-xs transition-colors shrink-0"
                >
                    <FileSpreadsheet class="w-4 h-4" />
                    <span>
                        {{ isSuperAdmin ? 'Export Excel (3 Tab Role)' : 'Export Excel (2 Tab: Pekon & SPPG)' }}
                    </span>
                </a>
            </div>

            <!-- KPI Summary -->
            <div class="grid grid-cols-2 lg:grid-cols-4 gap-3.5">
                <div class="bg-white rounded-xl border border-slate-200 p-4">
                    <span class="text-[11px] font-bold text-slate-500 flex items-center gap-1.5">
                        <Users class="w-3.5 h-3.5 text-[#006c3a]" /> Total Operator
                    </span>
                    <p class="text-2xl font-black text-[#024425] mt-1 tabular-nums">{{ stats.total }}</p>
                    <p v-if="isSuperAdmin" class="text-[10.5px] text-slate-400 mt-0.5">
                        {{ stats.kecamatan_count }} Kec. • {{ stats.pekon_count }} Pekon • {{ stats.sppg_count }} SPPG
                    </p>
                    <p v-else class="text-[10.5px] text-slate-400 mt-0.5">
                        {{ stats.pekon_count }} Pekon • {{ stats.sppg_count }} Pengelola SPPG
                    </p>
                </div>

                <div class="bg-emerald-50/70 rounded-xl border border-emerald-200 p-4">
                    <span class="text-[11px] font-bold text-[#024425] flex items-center gap-1.5">
                        <CheckCircle2 class="w-3.5 h-3.5 text-[#006c3a]" /> Nomor WA Lengkap
                    </span>
                    <p class="text-2xl font-black text-[#024425] mt-1 tabular-nums">{{ stats.phone_complete }}</p>
                    <p class="text-[10.5px] text-emerald-800 mt-0.5">Siap dihubungi via WhatsApp</p>
                </div>

                <div class="bg-white rounded-xl border border-rose-200 p-4">
                    <span class="text-[11px] font-bold text-rose-700 flex items-center gap-1.5">
                        <AlertCircle class="w-3.5 h-3.5 text-rose-600" /> Belum Lengkapi WA
                    </span>
                    <p class="text-2xl font-black text-rose-700 mt-1 tabular-nums">{{ stats.phone_missing }}</p>
                    <p class="text-[10.5px] text-slate-400 mt-0.5">Akan muncul popup pengingat saat login</p>
                </div>

                <div class="bg-white rounded-xl border border-slate-200 p-4">
                    <span class="text-[11px] font-bold text-slate-500 flex items-center gap-1.5">
                        <Phone class="w-3.5 h-3.5 text-[#006c3a]" /> Persentase Kelengkapan
                    </span>
                    <p class="text-2xl font-black text-slate-900 mt-1 tabular-nums">{{ completionPct }}%</p>
                    <div class="w-full h-1.5 bg-slate-100 rounded-full overflow-hidden mt-2">
                        <div class="h-full bg-[#006c3a] rounded-full transition-all" :style="{ width: `${completionPct}%` }" />
                    </div>
                </div>
            </div>

            <!-- Filter & Tabel Paginasi 10 Data/Halaman -->
            <section class="bg-white rounded-xl border border-slate-200 shadow-xs overflow-hidden">
                <div class="p-4 border-b border-slate-100 flex flex-col lg:flex-row lg:items-center justify-between gap-3">
                    <!-- Search Input -->
                    <div class="relative flex-1 max-w-md">
                        <Search class="w-3.5 h-3.5 text-slate-400 absolute left-3 top-1/2 -translate-y-1/2" />
                        <input
                            v-model="searchQuery"
                            type="text"
                            placeholder="Cari nama, email, nomor HP/WA, pekon, kecamatan..."
                            class="w-full pl-9 pr-3 py-2 rounded-lg border border-slate-300 text-xs outline-none focus:border-[#006c3a]"
                        />
                    </div>

                    <!-- Filters -->
                    <div class="flex flex-wrap items-center gap-2">
                        <select
                            v-model="roleFilter"
                            class="px-3 py-2 rounded-lg border border-slate-300 bg-white text-xs font-semibold outline-none focus:border-[#006c3a]"
                        >
                            <option value="all">{{ isSuperAdmin ? 'Semua Role (3 Role)' : 'Semua Role (Pekon & SPPG)' }}</option>
                            <option v-if="isSuperAdmin" value="admin_kecamatan">Admin Kecamatan ({{ stats.kecamatan_count }})</option>
                            <option value="admin_pekon">Admin Pekon ({{ stats.pekon_count }})</option>
                            <option value="pengelola_sppg">Pengelola SPPG ({{ stats.sppg_count }})</option>
                        </select>

                        <select
                            v-model="phoneFilter"
                            class="px-3 py-2 rounded-lg border border-slate-300 bg-white text-xs font-semibold outline-none focus:border-[#006c3a]"
                        >
                            <option value="all">Semua Status Kontak WA</option>
                            <option value="complete">Sudah Lengkapi WA</option>
                            <option value="missing">Belum Lengkapi WA</option>
                        </select>
                    </div>
                </div>

                <div class="overflow-x-auto">
                    <table class="w-full text-left border-collapse text-xs">
                        <thead>
                            <tr class="bg-slate-50 border-b border-slate-200 text-[11px] font-extrabold uppercase text-slate-600">
                                <th class="py-3 px-4 w-12 text-center">No</th>
                                <th class="py-3 px-4">Identitas Operator</th>
                                <th class="py-3 px-4">Peran &amp; Wilayah</th>
                                <th class="py-3 px-4">Email Login</th>
                                <th class="py-3 px-4">No. HP / WhatsApp</th>
                                <th class="py-3 px-4">Login Terakhir</th>
                            </tr>
                        </thead>
                        <tbody class="divide-y divide-slate-100">
                            <tr v-for="(op, idx) in paginatedOperators" :key="op.id" class="hover:bg-emerald-50/30">
                                <td class="py-3.5 px-4 text-center font-bold text-slate-400 tabular-nums">
                                    {{ (currentPage - 1) * perPage + idx + 1 }}
                                </td>
                                <td class="py-3.5 px-4">
                                    <div class="flex items-center gap-2.5">
                                        <div class="w-8 h-8 rounded-full bg-[#024425] text-white text-[10px] font-extrabold flex items-center justify-center overflow-hidden shrink-0">
                                            <img v-if="op.avatar_path" :src="op.avatar_path" :alt="op.name" class="w-full h-full object-cover" />
                                            <span v-else>{{ initials(op.name) }}</span>
                                        </div>
                                        <div class="min-w-0">
                                            <div class="font-extrabold text-slate-900 truncate max-w-[220px]">{{ op.name }}</div>
                                            <div class="text-[10.5px] text-slate-500 truncate max-w-[220px]">
                                                {{ op.position_title || 'Jabatan belum diisi' }}
                                            </div>
                                        </div>
                                    </div>
                                </td>
                                <td class="py-3.5 px-4">
                                    <span :class="[roleBadge(op.role).cls, 'inline-block px-2 py-0.5 rounded text-[10px] font-bold uppercase']">
                                        {{ roleBadge(op.role).label }}
                                    </span>
                                    <div class="text-[11px] text-slate-600 mt-1 flex items-center gap-1">
                                        <MapPin class="w-3 h-3 text-[#006c3a] shrink-0" />
                                        <span>
                                            {{ op.village_name ? `${op.village_name}, ` : '' }}Kec. {{ op.district_name || '-' }}
                                        </span>
                                    </div>
                                </td>
                                <td class="py-3.5 px-4 font-mono text-[11px] text-slate-700">
                                    <span class="inline-flex items-center gap-1">
                                        <Mail class="w-3 h-3 text-slate-400 shrink-0" />
                                        {{ op.email }}
                                    </span>
                                </td>
                                <td class="py-3.5 px-4 whitespace-nowrap">
                                    <a
                                        v-if="op.phone && op.phone.trim()"
                                        :href="toWhatsappUrl(op.phone)"
                                        target="_blank"
                                        rel="noopener noreferrer"
                                        class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-md bg-emerald-50 hover:bg-emerald-100 border border-emerald-200 text-[#024425] font-mono font-bold text-[11px] transition-colors"
                                    >
                                        <Phone class="w-3 h-3 text-[#006c3a]" />
                                        <span>{{ op.phone }}</span>
                                        <ExternalLink class="w-2.5 h-2.5 opacity-60" />
                                    </a>
                                    <span
                                        v-else
                                        class="inline-flex items-center gap-1 px-2.5 py-1 rounded-md bg-rose-50 border border-rose-200 text-rose-700 text-[10.5px] font-bold"
                                    >
                                        <AlertCircle class="w-3 h-3" />
                                        <span>Belum Diisi</span>
                                    </span>
                                </td>
                                <td class="py-3.5 px-4 text-[11px] text-slate-500 whitespace-nowrap">
                                    {{ op.last_login_label }}
                                </td>
                            </tr>
                            <tr v-if="paginatedOperators.length === 0">
                                <td colspan="6" class="py-10 text-center text-slate-400">
                                    Tidak ada data operator yang sesuai dengan pencarian atau filter.
                                </td>
                            </tr>
                        </tbody>
                    </table>
                </div>

                <!-- Pagination Bar (10 data per halaman) -->
                <div class="px-4 py-3.5 bg-slate-50 border-t border-slate-200 flex flex-col sm:flex-row sm:items-center justify-between gap-3 text-xs">
                    <span class="text-slate-600 font-medium">
                        Menampilkan <strong>{{ startRowNum }}–{{ endRowNum }}</strong> dari <strong>{{ filteredOperators.length }}</strong> operator (10 data/halaman)
                    </span>

                    <div class="flex items-center gap-1">
                        <button
                            type="button"
                            :disabled="currentPage <= 1"
                            class="inline-flex items-center gap-1 px-2.5 py-1.5 rounded-md border border-slate-300 bg-white hover:bg-slate-100 disabled:opacity-45 disabled:cursor-not-allowed text-xs font-bold text-slate-700 cursor-pointer"
                            @click="currentPage = Math.max(1, currentPage - 1)"
                        >
                            <ChevronLeft class="w-3.5 h-3.5" />
                            <span>Prev</span>
                        </button>

                        <button
                            v-for="p in visiblePages"
                            :key="p"
                            type="button"
                            :class="[
                                p === currentPage
                                    ? 'bg-[#024425] text-white border-[#024425]'
                                    : 'bg-white text-slate-700 border-slate-300 hover:bg-slate-100',
                                'w-8 h-8 rounded-md border text-xs font-bold cursor-pointer',
                            ]"
                            @click="currentPage = p"
                        >
                            {{ p }}
                        </button>

                        <button
                            type="button"
                            :disabled="currentPage >= totalPages"
                            class="inline-flex items-center gap-1 px-2.5 py-1.5 rounded-md border border-slate-300 bg-white hover:bg-slate-100 disabled:opacity-45 disabled:cursor-not-allowed text-xs font-bold text-slate-700 cursor-pointer"
                            @click="currentPage = Math.min(totalPages, currentPage + 1)"
                        >
                            <span>Next</span>
                            <ChevronRight class="w-3.5 h-3.5" />
                        </button>
                    </div>
                </div>
            </section>
        </div>
    </AdminLayout>
</template>
