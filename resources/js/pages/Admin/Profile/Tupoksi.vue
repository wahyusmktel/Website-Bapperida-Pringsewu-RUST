<script setup lang="ts">
import { Head, useForm } from '@inertiajs/vue3';
import AdminLayout, { type BreadcrumbItem } from '@/layouts/AdminLayout.vue';
import { notify } from '@/lib/toast';
import {
    FileCheck,
    Save,
    Loader2,
    ExternalLink,
    Plus,
    Trash2,
    Layers,
    ShieldCheck,
} from 'lucide-vue-next';

interface FunctionItem {
    number: string;
    text: string;
}

interface UnitDutyItem {
    code: string;
    unit: string;
    head: string;
    duties: string[];
}

interface TupoksiData {
    id: string;
    hero_title: string;
    hero_subtitle: string;
    main_duty: string;
    legal_basis: string;
    official_functions: FunctionItem[];
    unit_duties: UnitDutyItem[];
}

interface Props {
    tupoksi: TupoksiData;
}

const props = defineProps<Props>();

const breadcrumbs: BreadcrumbItem[] = [
    { label: 'Admin', href: '/admin/dashboard' },
    { label: 'Profil & Kelembagaan' },
    { label: 'Tugas Pokok & Fungsi (TUPOKSI)' },
];

const form = useForm({
    hero_title: props.tupoksi.hero_title,
    hero_subtitle: props.tupoksi.hero_subtitle,
    main_duty: props.tupoksi.main_duty,
    legal_basis: props.tupoksi.legal_basis,
    official_functions: props.tupoksi.official_functions.map((f) => ({ ...f })),
    unit_duties: props.tupoksi.unit_duties.map((u) => ({
        ...u,
        duties: [...u.duties],
    })),
});

const addFunction = () => {
    const nextNum = String(form.official_functions.length + 1).padStart(2, '0');
    form.official_functions.push({ number: nextNum, text: '' });
};

const removeFunction = (idx: number) => {
    form.official_functions.splice(idx, 1);
};

const addUnit = () => {
    form.unit_duties.push({
        code: '',
        unit: '',
        head: '',
        duties: [''],
    });
};

const removeUnit = (idx: number) => {
    form.unit_duties.splice(idx, 1);
};

const addDutyLine = (unitIdx: number) => {
    form.unit_duties[unitIdx].duties.push('');
};

const removeDutyLine = (unitIdx: number, dutyIdx: number) => {
    form.unit_duties[unitIdx].duties.splice(dutyIdx, 1);
};

const submit = () => {
    if (form.processing) return;
    form.put('/admin/profil/tupoksi', {
        preserveScroll: true,
        onSuccess: () => {
            notify.success(
                'TUPOKSI Disimpan',
                'Seluruh perubahan halaman /profil/tupoksi telah diperbarui.'
            );
        },
        onError: (errors: Record<string, string>) => {
            notify.error('Gagal Menyimpan', Object.values(errors)[0] || 'Periksa kembali isian formulir.');
        },
    });
};
</script>

<template>
    <Head title="Tugas Pokok & Fungsi (TUPOKSI) - Admin BAPPERIDA Kabupaten Pringsewu" />

    <AdminLayout title="Tugas Pokok & Fungsi (TUPOKSI)" :breadcrumbs="breadcrumbs">
        <form @submit.prevent="submit" class="space-y-6">
            <!-- Header Bar -->
            <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                <div>
                    <span class="text-[11px] font-extrabold uppercase tracking-wider text-[#006c3a]">
                        Pengelolaan Profil &amp; Kelembagaan
                    </span>
                    <h2 class="text-xl font-extrabold text-slate-900 tracking-tight">
                        Konten Halaman Tugas Pokok &amp; Fungsi (TUPOKSI)
                    </h2>
                </div>
                <div class="flex flex-wrap items-center gap-2">
                    <a
                        href="/profil/tupoksi"
                        target="_blank"
                        rel="noopener noreferrer"
                        class="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-md border border-slate-200 bg-white hover:bg-emerald-50 text-xs font-bold text-[#024425]"
                    >
                        <FileCheck class="w-3.5 h-3.5 text-[#006c3a]" />
                        <span>Lihat Halaman Publik</span>
                        <ExternalLink class="w-3.5 h-3.5" />
                    </a>
                    <button
                        type="submit"
                        :disabled="form.processing"
                        class="nav-gloss inline-flex items-center gap-2 px-5 py-2 rounded-md bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold cursor-pointer"
                    >
                        <Loader2 v-if="form.processing" class="w-3.5 h-3.5 animate-spin" />
                        <Save v-else class="w-3.5 h-3.5" />
                        <span>Simpan Semua Perubahan</span>
                    </button>
                </div>
            </div>

            <!-- 1. Header & Tugas Pokok -->
            <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 sm:p-6 space-y-4">
                <h3 class="text-xs font-extrabold uppercase tracking-wider text-[#024425] pb-2 border-b border-slate-100">
                    1. Header, Tugas Pokok &amp; Landasan Hukum
                </h3>
                <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">Judul Utama Halaman *</label>
                        <input v-model="form.hero_title" type="text" required class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs font-bold outline-none focus:border-[#006c3a]" />
                    </div>
                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">Dasar Hukum / Perbup *</label>
                        <input v-model="form.legal_basis" type="text" required class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                    </div>
                    <div class="md:col-span-2">
                        <label class="block text-xs font-bold text-slate-700 mb-1">Subjudul Header (SEO Meta Description) *</label>
                        <textarea v-model="form.hero_subtitle" rows="2" required class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                    </div>
                    <div class="md:col-span-2">
                        <label class="block text-xs font-bold text-slate-700 mb-1">Rumusan Tugas Pokok BAPPERIDA *</label>
                        <textarea v-model="form.main_duty" rows="3" required class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs font-semibold outline-none focus:border-[#006c3a]" />
                    </div>
                </div>
            </section>

            <!-- 2. 4 Fungsi Utama -->
            <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 sm:p-6 space-y-4">
                <div class="flex items-center justify-between gap-2 pb-2 border-b border-slate-100">
                    <h3 class="text-xs font-extrabold uppercase tracking-wider text-[#024425] inline-flex items-center gap-1.5">
                        <ShieldCheck class="w-4 h-4 text-[#006c3a]" />
                        <span>2. Fungsi Utama BAPPERIDA ({{ form.official_functions.length }} Butir)</span>
                    </h3>
                    <button
                        type="button"
                        class="inline-flex items-center gap-1 px-3 py-1.5 rounded-xs bg-emerald-50 hover:bg-[#024425] text-[#024425] hover:text-white border border-emerald-200 text-[11px] font-bold cursor-pointer transition-colors"
                        @click="addFunction"
                    >
                        <Plus class="w-3.5 h-3.5" />
                        <span>Tambah Fungsi</span>
                    </button>
                </div>

                <div class="space-y-2.5">
                    <div
                        v-for="(fn, idx) in form.official_functions"
                        :key="idx"
                        class="flex items-start gap-2.5 p-3 rounded-sm border border-slate-200 bg-slate-50/60"
                    >
                        <input v-model="fn.number" type="text" placeholder="01" class="w-14 px-2 py-2 rounded-xs border border-slate-300 bg-white text-xs font-mono font-bold text-center text-[#024425] outline-none focus:border-[#006c3a]" />
                        <textarea v-model="fn.text" rows="2" placeholder="Uraian butir fungsi..." class="flex-1 px-2.5 py-1.5 rounded-xs border border-slate-300 bg-white text-xs outline-none focus:border-[#006c3a]" />
                        <button type="button" class="p-2 rounded-xs border border-slate-200 bg-white hover:bg-rose-50 text-slate-500 hover:text-rose-700 cursor-pointer" @click="removeFunction(idx)">
                            <Trash2 class="w-3.5 h-3.5" />
                        </button>
                    </div>
                </div>
            </section>

            <!-- 3. Rincian Tugas Sekretariat & 5 Bidang -->
            <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 sm:p-6 space-y-4">
                <div class="flex items-center justify-between gap-2 pb-2 border-b border-slate-100">
                    <h3 class="text-xs font-extrabold uppercase tracking-wider text-[#024425] inline-flex items-center gap-1.5">
                        <Layers class="w-4 h-4 text-[#006c3a]" />
                        <span>3. Rincian Tugas per Unit Kerja ({{ form.unit_duties.length }} Unit)</span>
                    </h3>
                    <button
                        type="button"
                        class="inline-flex items-center gap-1 px-3 py-1.5 rounded-xs bg-emerald-50 hover:bg-[#024425] text-[#024425] hover:text-white border border-emerald-200 text-[11px] font-bold cursor-pointer transition-colors"
                        @click="addUnit"
                    >
                        <Plus class="w-3.5 h-3.5" />
                        <span>Tambah Unit Kerja</span>
                    </button>
                </div>

                <div class="grid grid-cols-1 lg:grid-cols-2 gap-4">
                    <div
                        v-for="(u, uIdx) in form.unit_duties"
                        :key="uIdx"
                        class="p-4 rounded-sm border border-slate-200 bg-slate-50/60 space-y-3"
                    >
                        <div class="flex items-center gap-2">
                            <input v-model="u.code" type="text" placeholder="PPE" class="w-28 px-2.5 py-1.5 rounded-xs border border-slate-300 bg-white text-xs font-mono font-bold uppercase text-[#024425] outline-none focus:border-[#006c3a]" />
                            <input v-model="u.unit" type="text" placeholder="Nama lengkap unit / bidang..." class="flex-1 px-2.5 py-1.5 rounded-xs border border-slate-300 bg-white text-xs font-bold outline-none focus:border-[#006c3a]" />
                            <button type="button" class="p-1.5 rounded-xs border border-slate-200 bg-white hover:bg-rose-50 text-slate-500 hover:text-rose-700 cursor-pointer" @click="removeUnit(uIdx)">
                                <Trash2 class="w-3.5 h-3.5" />
                            </button>
                        </div>

                        <textarea v-model="u.head" rows="2" placeholder="Ringkasan tugas pokok unit kerja..." class="w-full px-2.5 py-1.5 rounded-xs border border-slate-300 bg-white text-xs outline-none focus:border-[#006c3a]" />

                        <div class="space-y-1.5">
                            <div class="flex items-center justify-between">
                                <span class="text-[10px] font-extrabold uppercase text-slate-500">Uraian Fungsi Operasional</span>
                                <button type="button" class="text-[11px] font-bold text-[#006c3a] hover:underline cursor-pointer" @click="addDutyLine(uIdx)">
                                    + Tambah Butir
                                </button>
                            </div>
                            <div v-for="(_, dIdx) in u.duties" :key="dIdx" class="flex items-center gap-1.5">
                                <input v-model="u.duties[dIdx]" type="text" placeholder="Butir uraian fungsi..." class="flex-1 px-2.5 py-1.5 rounded-xs border border-slate-300 bg-white text-xs outline-none focus:border-[#006c3a]" />
                                <button type="button" class="p-1.5 rounded-xs text-slate-400 hover:text-rose-600 cursor-pointer" @click="removeDutyLine(uIdx, dIdx)">
                                    <Trash2 class="w-3 h-3" />
                                </button>
                            </div>
                        </div>
                    </div>
                </div>

                <div class="flex justify-end pt-3 border-t border-slate-100">
                    <button
                        type="submit"
                        :disabled="form.processing"
                        class="nav-gloss inline-flex items-center gap-2 px-6 py-2.5 rounded-md bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold cursor-pointer"
                    >
                        <Loader2 v-if="form.processing" class="w-4 h-4 animate-spin" />
                        <Save v-else class="w-4 h-4" />
                        <span>Simpan TUPOKSI</span>
                    </button>
                </div>
            </section>
        </form>
    </AdminLayout>
</template>
