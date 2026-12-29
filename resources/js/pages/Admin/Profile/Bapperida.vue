<script setup lang="ts">
import { Head, useForm } from '@inertiajs/vue3';
import AdminLayout, { type BreadcrumbItem } from '@/layouts/AdminLayout.vue';
import RichTextEditor from '@/components/RichTextEditor.vue';
import { notify } from '@/lib/toast';
import {
    Building2,
    Save,
    Loader2,
    ExternalLink,
    Plus,
    Trash2,
    Scale,
    CheckCircle2,
} from 'lucide-vue-next';

interface LegalBasicItem {
    code: string;
    title: string;
}

interface ScopePointItem {
    number: string;
    title: string;
    desc: string;
}

interface AgencyProfileData {
    id: string;
    hero_badge: string;
    hero_title: string;
    hero_subtitle: string;
    slogan: string;
    motto_label: string;
    motto_description: string;
    history_label: string;
    history_title: string;
    history_body: string;
    official_name: string;
    agency_type: string;
    latest_regulation: string;
    core_focus: string;
    office_address: string;
    main_commitment: string;
    legal_basics: LegalBasicItem[];
    scope_points: ScopePointItem[];
}

interface Props {
    profile: AgencyProfileData;
}

const props = defineProps<Props>();

const breadcrumbs: BreadcrumbItem[] = [
    { label: 'Admin', href: '/admin/dashboard' },
    { label: 'Profil & Kelembagaan' },
    { label: 'Profil BAPPERIDA' },
];

const form = useForm({
    hero_badge: props.profile.hero_badge,
    hero_title: props.profile.hero_title,
    hero_subtitle: props.profile.hero_subtitle,
    slogan: props.profile.slogan,
    motto_label: props.profile.motto_label,
    motto_description: props.profile.motto_description,
    history_label: props.profile.history_label,
    history_title: props.profile.history_title,
    history_body: props.profile.history_body,
    official_name: props.profile.official_name,
    agency_type: props.profile.agency_type,
    latest_regulation: props.profile.latest_regulation,
    core_focus: props.profile.core_focus,
    office_address: props.profile.office_address,
    main_commitment: props.profile.main_commitment,
    legal_basics: props.profile.legal_basics.map((l) => ({ ...l })),
    scope_points: props.profile.scope_points.map((s) => ({ ...s })),
});

const addLegalBasic = () => {
    form.legal_basics.push({ code: '', title: '' });
};

const removeLegalBasic = (idx: number) => {
    form.legal_basics.splice(idx, 1);
};

const addScopePoint = () => {
    const nextNum = String(form.scope_points.length + 1).padStart(2, '0');
    form.scope_points.push({ number: nextNum, title: '', desc: '' });
};

const removeScopePoint = (idx: number) => {
    form.scope_points.splice(idx, 1);
};

const submit = () => {
    if (form.processing) return;
    form.put('/admin/profil/bapperida', {
        preserveScroll: true,
        onSuccess: () => {
            notify.success(
                'Profil BAPPERIDA Disimpan',
                'Seluruh perubahan konten halaman /profil/bapperida telah diperbarui secara langsung.'
            );
        },
        onError: (errors: Record<string, string>) => {
            notify.error('Gagal Menyimpan', Object.values(errors)[0] || 'Periksa kembali isian formulir.');
        },
    });
};
</script>

<template>
    <Head title="Profil BAPPERIDA - Admin BAPPERIDA Kabupaten Pringsewu" />

    <AdminLayout title="Profil BAPPERIDA" :breadcrumbs="breadcrumbs">
        <form @submit.prevent="submit" class="space-y-6">
            <!-- Header Bar -->
            <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                <div>
                    <span class="text-[11px] font-extrabold uppercase tracking-wider text-[#006c3a]">
                        Pengelolaan Profil &amp; Kelembagaan
                    </span>
                    <h2 class="text-xl font-extrabold text-slate-900 tracking-tight">
                        Konten Halaman Profil BAPPERIDA
                    </h2>
                </div>
                <div class="flex flex-wrap items-center gap-2">
                    <a
                        href="/profil/bapperida"
                        target="_blank"
                        rel="noopener noreferrer"
                        class="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-md border border-slate-200 bg-white hover:bg-emerald-50 text-xs font-bold text-[#024425]"
                    >
                        <Building2 class="w-3.5 h-3.5 text-[#006c3a]" />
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

            <!-- 1. Hero & Motto / Slogan -->
            <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 sm:p-6 space-y-4">
                <h3 class="text-xs font-extrabold uppercase tracking-wider text-[#024425] pb-2 border-b border-slate-100">
                    1. Header, Slogan &amp; Motto Pengabdian
                </h3>
                <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">Label Kecil Header *</label>
                        <input v-model="form.hero_badge" type="text" required class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs font-semibold outline-none focus:border-[#006c3a]" />
                    </div>
                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">Slogan Resmi BAPPERIDA *</label>
                        <input v-model="form.slogan" type="text" required class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs font-semibold outline-none focus:border-[#006c3a]" />
                    </div>
                    <div class="md:col-span-2">
                        <label class="block text-xs font-bold text-slate-700 mb-1">Judul Utama Halaman *</label>
                        <input v-model="form.hero_title" type="text" required class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs font-bold outline-none focus:border-[#006c3a]" />
                    </div>
                    <div class="md:col-span-2">
                        <label class="block text-xs font-bold text-slate-700 mb-1">Subjudul / Deskripsi Singkat Header (SEO Meta Description) *</label>
                        <textarea v-model="form.hero_subtitle" rows="2" required class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                    </div>
                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">Label Banner Motto *</label>
                        <input v-model="form.motto_label" type="text" required class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs font-semibold outline-none focus:border-[#006c3a]" />
                    </div>
                    <div class="md:col-span-2">
                        <label class="block text-xs font-bold text-slate-700 mb-1">Uraian Komitmen Pengabdian *</label>
                        <textarea v-model="form.motto_description" rows="2" required class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                    </div>
                </div>
            </section>

            <!-- 2. Sejarah & Identitas Lembaga -->
            <section class="grid grid-cols-1 lg:grid-cols-12 gap-6 items-start">
                <div class="lg:col-span-7 bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 sm:p-6 space-y-4">
                    <h3 class="text-xs font-extrabold uppercase tracking-wider text-[#024425] pb-2 border-b border-slate-100">
                        2. Sejarah &amp; Transformasi Kelembagaan
                    </h3>
                    <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
                        <div>
                            <label class="block text-xs font-bold text-slate-700 mb-1">Label Seksi *</label>
                            <input v-model="form.history_label" type="text" required class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                        </div>
                        <div>
                            <label class="block text-xs font-bold text-slate-700 mb-1">Judul Sejarah *</label>
                            <input v-model="form.history_title" type="text" required class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-bold outline-none focus:border-[#006c3a]" />
                        </div>
                    </div>
                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1.5">Narasi Sejarah &amp; Transformasi (Rich Text) *</label>
                        <RichTextEditor v-model="form.history_body" min-height="220px" />
                    </div>
                </div>

                <div class="lg:col-span-5 bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 sm:p-6 space-y-3.5">
                    <h3 class="text-xs font-extrabold uppercase tracking-wider text-[#024425] pb-2 border-b border-slate-100">
                        3. Kartu Identitas Lembaga
                    </h3>
                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">Nama Resmi *</label>
                        <input v-model="form.official_name" type="text" required class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                    </div>
                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">Tipe Lembaga *</label>
                        <input v-model="form.agency_type" type="text" required class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                    </div>
                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">Regulasi Terkini *</label>
                        <input v-model="form.latest_regulation" type="text" required class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-semibold text-[#006c3a] outline-none focus:border-[#006c3a]" />
                    </div>
                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">Fokus Fungsi *</label>
                        <input v-model="form.core_focus" type="text" required class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                    </div>
                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">Alamat Kantor *</label>
                        <input v-model="form.office_address" type="text" required class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                    </div>
                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">Komitmen Utama *</label>
                        <textarea v-model="form.main_commitment" rows="3" required class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                    </div>
                </div>
            </section>

            <!-- 4. Dasar Hukum Pembentukan & Penyelenggaraan -->
            <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 sm:p-6 space-y-4">
                <div class="flex items-center justify-between gap-2 pb-2 border-b border-slate-100">
                    <h3 class="text-xs font-extrabold uppercase tracking-wider text-[#024425] inline-flex items-center gap-1.5">
                        <Scale class="w-4 h-4 text-[#006c3a]" />
                        <span>4. Dasar Hukum Pembentukan &amp; Penyelenggaraan ({{ form.legal_basics.length }})</span>
                    </h3>
                    <button
                        type="button"
                        class="inline-flex items-center gap-1 px-3 py-1.5 rounded-xs bg-emerald-50 hover:bg-[#024425] text-[#024425] hover:text-white border border-emerald-200 text-[11px] font-bold cursor-pointer transition-colors"
                        @click="addLegalBasic"
                    >
                        <Plus class="w-3.5 h-3.5" />
                        <span>Tambah Dasar Hukum</span>
                    </button>
                </div>

                <div class="grid grid-cols-1 md:grid-cols-2 gap-3">
                    <div
                        v-for="(law, idx) in form.legal_basics"
                        :key="idx"
                        class="p-3.5 rounded-sm border border-slate-200 bg-slate-50/60 space-y-2 relative"
                    >
                        <div class="flex items-center gap-2">
                            <input
                                v-model="law.code"
                                type="text"
                                placeholder="Contoh: Perda No. 6 / 2024"
                                class="flex-1 px-2.5 py-1.5 rounded-xs border border-slate-300 bg-white text-xs font-bold text-[#024425] outline-none focus:border-[#006c3a]"
                            />
                            <button
                                type="button"
                                class="p-1.5 rounded-xs border border-slate-200 bg-white hover:bg-rose-50 text-slate-500 hover:text-rose-700 cursor-pointer"
                                title="Hapus"
                                @click="removeLegalBasic(idx)"
                            >
                                <Trash2 class="w-3.5 h-3.5" />
                            </button>
                        </div>
                        <input
                            v-model="law.title"
                            type="text"
                            placeholder="Judul / ringkasan peraturan..."
                            class="w-full px-2.5 py-1.5 rounded-xs border border-slate-300 bg-white text-xs outline-none focus:border-[#006c3a]"
                        />
                    </div>
                </div>
            </section>

            <!-- 5. Ruang Lingkup Utama BAPPERIDA -->
            <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 sm:p-6 space-y-4">
                <div class="flex items-center justify-between gap-2 pb-2 border-b border-slate-100">
                    <h3 class="text-xs font-extrabold uppercase tracking-wider text-[#024425] inline-flex items-center gap-1.5">
                        <CheckCircle2 class="w-4 h-4 text-[#006c3a]" />
                        <span>5. Ruang Lingkup Utama BAPPERIDA ({{ form.scope_points.length }})</span>
                    </h3>
                    <button
                        type="button"
                        class="inline-flex items-center gap-1 px-3 py-1.5 rounded-xs bg-emerald-50 hover:bg-[#024425] text-[#024425] hover:text-white border border-emerald-200 text-[11px] font-bold cursor-pointer transition-colors"
                        @click="addScopePoint"
                    >
                        <Plus class="w-3.5 h-3.5" />
                        <span>Tambah Ruang Lingkup</span>
                    </button>
                </div>

                <div class="grid grid-cols-1 md:grid-cols-2 gap-3.5">
                    <div
                        v-for="(scope, idx) in form.scope_points"
                        :key="idx"
                        class="p-4 rounded-sm border border-slate-200 bg-slate-50/60 space-y-2"
                    >
                        <div class="flex items-center gap-2">
                            <input
                                v-model="scope.number"
                                type="text"
                                placeholder="01"
                                class="w-14 px-2 py-1.5 rounded-xs border border-slate-300 bg-white text-xs font-mono font-bold text-center text-[#024425] outline-none focus:border-[#006c3a]"
                            />
                            <input
                                v-model="scope.title"
                                type="text"
                                placeholder="Judul ruang lingkup..."
                                class="flex-1 px-2.5 py-1.5 rounded-xs border border-slate-300 bg-white text-xs font-bold outline-none focus:border-[#006c3a]"
                            />
                            <button
                                type="button"
                                class="p-1.5 rounded-xs border border-slate-200 bg-white hover:bg-rose-50 text-slate-500 hover:text-rose-700 cursor-pointer"
                                title="Hapus"
                                @click="removeScopePoint(idx)"
                            >
                                <Trash2 class="w-3.5 h-3.5" />
                            </button>
                        </div>
                        <textarea
                            v-model="scope.desc"
                            rows="2"
                            placeholder="Uraian ruang lingkup..."
                            class="w-full px-2.5 py-1.5 rounded-xs border border-slate-300 bg-white text-xs outline-none focus:border-[#006c3a]"
                        />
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
                        <span>Simpan Profil BAPPERIDA</span>
                    </button>
                </div>
            </section>
        </form>
    </AdminLayout>
</template>
