<script setup lang="ts">
import { Head, useForm } from '@inertiajs/vue3';
import AdminLayout, { type BreadcrumbItem } from '@/layouts/AdminLayout.vue';
import { notify } from '@/lib/toast';
import {
    Compass,
    Save,
    Loader2,
    ExternalLink,
    Plus,
    Trash2,
    Target,
    CheckCircle2,
} from 'lucide-vue-next';

interface PillarOrMissionItem {
    number: string;
    title: string;
    desc: string;
}

interface VisionMissionData {
    id: string;
    period_label: string;
    hero_title: string;
    hero_subtitle: string;
    vision_headline: string;
    vision_acronym: string;
    vision_description: string;
    vision_pillars: PillarOrMissionItem[];
    mission_title: string;
    mission_period: string;
    mission_intro: string;
    missions: PillarOrMissionItem[];
    cta_title: string;
    cta_description: string;
}

interface Props {
    visionMission: VisionMissionData;
}

const props = defineProps<Props>();

const breadcrumbs: BreadcrumbItem[] = [
    { label: 'Admin', href: '/admin/dashboard' },
    { label: 'Profil & Kelembagaan' },
    { label: 'Visi & Misi' },
];

const form = useForm({
    period_label: props.visionMission.period_label,
    hero_title: props.visionMission.hero_title,
    hero_subtitle: props.visionMission.hero_subtitle,
    vision_headline: props.visionMission.vision_headline,
    vision_acronym: props.visionMission.vision_acronym,
    vision_description: props.visionMission.vision_description,
    vision_pillars: props.visionMission.vision_pillars.map((p) => ({ ...p })),
    mission_title: props.visionMission.mission_title,
    mission_period: props.visionMission.mission_period,
    mission_intro: props.visionMission.mission_intro,
    missions: props.visionMission.missions.map((m) => ({ ...m })),
    cta_title: props.visionMission.cta_title,
    cta_description: props.visionMission.cta_description,
});

const addPillar = () => {
    const nextNum = String(form.vision_pillars.length + 1).padStart(2, '0');
    form.vision_pillars.push({ number: nextNum, title: '', desc: '' });
};

const removePillar = (idx: number) => {
    form.vision_pillars.splice(idx, 1);
};

const addMission = () => {
    const nextNum = String(form.missions.length + 1).padStart(2, '0');
    form.missions.push({ number: nextNum, title: '', desc: '' });
};

const removeMission = (idx: number) => {
    form.missions.splice(idx, 1);
};

const submit = () => {
    if (form.processing) return;
    form.put('/admin/profil/visi-misi', {
        preserveScroll: true,
        onSuccess: () => {
            notify.success(
                'Visi & Misi Disimpan',
                'Seluruh perubahan konten halaman /profil/visi-misi telah diperbarui.'
            );
        },
        onError: (errors: Record<string, string>) => {
            notify.error('Gagal Menyimpan', Object.values(errors)[0] || 'Periksa kembali isian formulir.');
        },
    });
};
</script>

<template>
    <Head title="Visi & Misi - Admin BAPPERIDA Kabupaten Pringsewu" />

    <AdminLayout title="Visi & Misi" :breadcrumbs="breadcrumbs">
        <form @submit.prevent="submit" class="space-y-6">
            <!-- Header Bar -->
            <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                <div>
                    <span class="text-[11px] font-extrabold uppercase tracking-wider text-[#006c3a]">
                        Pengelolaan Profil &amp; Kelembagaan
                    </span>
                    <h2 class="text-xl font-extrabold text-slate-900 tracking-tight">
                        Konten Halaman Visi &amp; Misi Kabupaten Pringsewu
                    </h2>
                </div>
                <div class="flex flex-wrap items-center gap-2">
                    <a
                        href="/profil/visi-misi"
                        target="_blank"
                        rel="noopener noreferrer"
                        class="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-md border border-slate-200 bg-white hover:bg-emerald-50 text-xs font-bold text-[#024425]"
                    >
                        <Compass class="w-3.5 h-3.5 text-[#006c3a]" />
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

            <!-- 1. Header & Visi Utama -->
            <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 sm:p-6 space-y-4">
                <h3 class="text-xs font-extrabold uppercase tracking-wider text-[#024425] pb-2 border-b border-slate-100">
                    1. Header &amp; Visi Daerah
                </h3>
                <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">Label Periode Haluan *</label>
                        <input v-model="form.period_label" type="text" required class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs font-semibold outline-none focus:border-[#006c3a]" />
                    </div>
                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">Judul Utama Halaman *</label>
                        <input v-model="form.hero_title" type="text" required class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs font-bold outline-none focus:border-[#006c3a]" />
                    </div>
                    <div class="md:col-span-2">
                        <label class="block text-xs font-bold text-slate-700 mb-1">Deskripsi Header (SEO Meta Description) *</label>
                        <textarea v-model="form.hero_subtitle" rows="2" required class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                    </div>
                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">Headline Visi Daerah *</label>
                        <input v-model="form.vision_headline" type="text" required class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs font-extrabold text-[#024425] outline-none focus:border-[#006c3a]" />
                    </div>
                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">Akronim / Penjabaran Singkat Visi *</label>
                        <input v-model="form.vision_acronym" type="text" required class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs font-semibold outline-none focus:border-[#006c3a]" />
                    </div>
                    <div class="md:col-span-2">
                        <label class="block text-xs font-bold text-slate-700 mb-1">Penjelasan Visi *</label>
                        <textarea v-model="form.vision_description" rows="2" required class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                    </div>
                </div>
            </section>

            <!-- 2. 6 Pilar Pokok Visi -->
            <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 sm:p-6 space-y-4">
                <div class="flex items-center justify-between gap-2 pb-2 border-b border-slate-100">
                    <h3 class="text-xs font-extrabold uppercase tracking-wider text-[#024425] inline-flex items-center gap-1.5">
                        <Target class="w-4 h-4 text-[#006c3a]" />
                        <span>2. Pilar Pokok Visi ({{ form.vision_pillars.length }})</span>
                    </h3>
                    <button
                        type="button"
                        class="inline-flex items-center gap-1 px-3 py-1.5 rounded-xs bg-emerald-50 hover:bg-[#024425] text-[#024425] hover:text-white border border-emerald-200 text-[11px] font-bold cursor-pointer transition-colors"
                        @click="addPillar"
                    >
                        <Plus class="w-3.5 h-3.5" />
                        <span>Tambah Pilar</span>
                    </button>
                </div>

                <div class="grid grid-cols-1 md:grid-cols-2 gap-3.5">
                    <div
                        v-for="(pillar, idx) in form.vision_pillars"
                        :key="idx"
                        class="p-4 rounded-sm border border-slate-200 bg-slate-50/60 space-y-2"
                    >
                        <div class="flex items-center gap-2">
                            <input v-model="pillar.number" type="text" placeholder="01" class="w-14 px-2 py-1.5 rounded-xs border border-slate-300 bg-white text-xs font-mono font-bold text-center text-[#024425] outline-none focus:border-[#006c3a]" />
                            <input v-model="pillar.title" type="text" placeholder="MANDIRI" class="flex-1 px-2.5 py-1.5 rounded-xs border border-slate-300 bg-white text-xs font-bold outline-none focus:border-[#006c3a]" />
                            <button type="button" class="p-1.5 rounded-xs border border-slate-200 bg-white hover:bg-rose-50 text-slate-500 hover:text-rose-700 cursor-pointer" @click="removePillar(idx)">
                                <Trash2 class="w-3.5 h-3.5" />
                            </button>
                        </div>
                        <textarea v-model="pillar.desc" rows="2" placeholder="Penjelasan pilar..." class="w-full px-2.5 py-1.5 rounded-xs border border-slate-300 bg-white text-xs outline-none focus:border-[#006c3a]" />
                    </div>
                </div>
            </section>

            <!-- 3. Misi Daerah -->
            <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 sm:p-6 space-y-4">
                <div class="flex items-center justify-between gap-2 pb-2 border-b border-slate-100">
                    <h3 class="text-xs font-extrabold uppercase tracking-wider text-[#024425] inline-flex items-center gap-1.5">
                        <CheckCircle2 class="w-4 h-4 text-[#006c3a]" />
                        <span>3. Misi Daerah ({{ form.missions.length }} Butir)</span>
                    </h3>
                    <button
                        type="button"
                        class="inline-flex items-center gap-1 px-3 py-1.5 rounded-xs bg-emerald-50 hover:bg-[#024425] text-[#024425] hover:text-white border border-emerald-200 text-[11px] font-bold cursor-pointer transition-colors"
                        @click="addMission"
                    >
                        <Plus class="w-3.5 h-3.5" />
                        <span>Tambah Misi</span>
                    </button>
                </div>

                <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">Judul Seksi Misi *</label>
                        <input v-model="form.mission_title" type="text" required class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-bold outline-none focus:border-[#006c3a]" />
                    </div>
                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">Periode Misi *</label>
                        <input v-model="form.mission_period" type="text" required class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-semibold outline-none focus:border-[#006c3a]" />
                    </div>
                    <div class="md:col-span-2">
                        <label class="block text-xs font-bold text-slate-700 mb-1">Pengantar Misi *</label>
                        <textarea v-model="form.mission_intro" rows="2" required class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                    </div>
                </div>

                <div class="grid grid-cols-1 md:grid-cols-2 gap-3.5 pt-2">
                    <div
                        v-for="(m, idx) in form.missions"
                        :key="idx"
                        class="p-4 rounded-sm border border-slate-200 bg-slate-50/60 space-y-2"
                    >
                        <div class="flex items-center gap-2">
                            <input v-model="m.number" type="text" placeholder="01" class="w-14 px-2 py-1.5 rounded-xs border border-slate-300 bg-white text-xs font-mono font-bold text-center text-[#024425] outline-none focus:border-[#006c3a]" />
                            <input v-model="m.title" type="text" placeholder="Judul butir misi..." class="flex-1 px-2.5 py-1.5 rounded-xs border border-slate-300 bg-white text-xs font-bold outline-none focus:border-[#006c3a]" />
                            <button type="button" class="p-1.5 rounded-xs border border-slate-200 bg-white hover:bg-rose-50 text-slate-500 hover:text-rose-700 cursor-pointer" @click="removeMission(idx)">
                                <Trash2 class="w-3.5 h-3.5" />
                            </button>
                        </div>
                        <textarea v-model="m.desc" rows="2" placeholder="Uraian misi..." class="w-full px-2.5 py-1.5 rounded-xs border border-slate-300 bg-white text-xs outline-none focus:border-[#006c3a]" />
                    </div>
                </div>
            </section>

            <!-- 4. Banner Penutup -->
            <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 sm:p-6 space-y-4">
                <h3 class="text-xs font-extrabold uppercase tracking-wider text-[#024425] pb-2 border-b border-slate-100">
                    4. Banner Penutup (Jejama Secancanan)
                </h3>
                <div class="space-y-3">
                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">Judul Banner Penutup *</label>
                        <input v-model="form.cta_title" type="text" required class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs font-bold outline-none focus:border-[#006c3a]" />
                    </div>
                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">Uraian Banner Penutup *</label>
                        <textarea v-model="form.cta_description" rows="2" required class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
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
                        <span>Simpan Visi &amp; Misi</span>
                    </button>
                </div>
            </section>
        </form>
    </AdminLayout>
</template>
