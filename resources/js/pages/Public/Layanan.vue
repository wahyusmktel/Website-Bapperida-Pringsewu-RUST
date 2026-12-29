<script setup lang="ts">
import { computed } from 'vue';
import { Head, Link } from '@inertiajs/vue3';
import PublicLayout from '@/layouts/PublicLayout.vue';
import {
    Home,
    ChevronRight,
    ExternalLink,
    ArrowRight,
    ShieldCheck,
    MessageSquareWarning,
    Star,
    CheckCircle2,
    Globe,
} from 'lucide-vue-next';

interface IkmSummary {
    total_respondents: number;
    ikm_score: number;
    mutu_grade: string;
    mutu_label: string;
}

interface ServiceWidgetItem {
    id: string;
    enabled: boolean;
    theme: string;
    badge: string;
    brand_title: string;
    brand_subtitle: string;
    icon_path: string;
    icon_full_logo: boolean;
    title: string;
    description: string;
    point_1: string;
    point_2: string;
    url: string;
    url_label: string;
    button_label: string;
    is_external: boolean;
    show_live_ikm_score: boolean;
}

interface ServicePageConfig {
    eyebrow: string;
    title: string;
    description: string;
    items: ServiceWidgetItem[];
}

interface Props {
    ikm_summary?: IkmSummary;
    page_config?: ServicePageConfig;
}

const props = defineProps<Props>();

const cfg = computed<ServicePageConfig>(() => ({
    eyebrow: props.page_config?.eyebrow || 'Layanan Publik BAPPERIDA Kabupaten Pringsewu',
    title: props.page_config?.title || 'Layanan Pengaduan & Survei Kepuasan Masyarakat',
    description:
        props.page_config?.description ||
        'Sampaikan aspirasi, pengaduan layanan, serta berikan penilaian mutu pelayanan BAPPERIDA Kabupaten Pringsewu melalui kanal resmi di bawah ini.',
    items: props.page_config?.items || [],
}));

const activeItems = computed(() => cfg.value.items.filter((i) => i.enabled));

const themeStyles = (theme: string) => {
    switch (theme) {
        case 'rose':
            return {
                cardHover: 'hover:shadow-rose-900/5 hover:border-rose-300/80',
                topBg: 'from-rose-50/90 via-white to-slate-50/80 border-rose-100/80',
                glow: 'bg-rose-200/20',
                badge: 'text-[#B91C1C] border-rose-200/80',
                logoBox: 'border-rose-100/90',
                titleHover: 'group-hover:text-[#B91C1C]',
                iconColor: 'text-[#D13630]',
                button: 'bg-[#D13630] group-hover:bg-[#B42722]',
                badgeIcon: MessageSquareWarning,
            };
        case 'blue':
            return {
                cardHover: 'hover:shadow-blue-900/5 hover:border-blue-300/80',
                topBg: 'from-blue-50/90 via-white to-slate-50/80 border-blue-100/80',
                glow: 'bg-blue-200/25',
                badge: 'text-blue-800 border-blue-200/80',
                logoBox: 'border-blue-100/90',
                titleHover: 'group-hover:text-blue-800',
                iconColor: 'text-blue-700',
                button: 'bg-blue-700 group-hover:bg-blue-800',
                badgeIcon: Globe,
            };
        case 'amber':
            return {
                cardHover: 'hover:shadow-amber-900/5 hover:border-amber-300/80',
                topBg: 'from-amber-50/80 via-white to-slate-50/80 border-amber-100/80',
                glow: 'bg-amber-200/25',
                badge: 'text-amber-800 border-amber-200/80',
                logoBox: 'border-amber-100/90',
                titleHover: 'group-hover:text-amber-800',
                iconColor: 'text-amber-700',
                button: 'bg-amber-700 group-hover:bg-amber-800',
                badgeIcon: Star,
            };
        default:
            return {
                cardHover: 'hover:shadow-emerald-900/5 hover:border-[#006c3a]/50',
                topBg: 'from-emerald-50/90 via-white to-slate-50/80 border-emerald-100/80',
                glow: 'bg-emerald-200/25',
                badge: 'text-[#024425] border-emerald-200/80',
                logoBox: 'border-emerald-100/90',
                titleHover: 'group-hover:text-[#024425]',
                iconColor: 'text-[#006c3a]',
                button: 'nav-gloss bg-[#024425] group-hover:bg-[#006c3a]',
                badgeIcon: Star,
            };
    }
};
</script>

<template>
    <Head>
        <title>{{ cfg.title }} - BAPPERIDA Kabupaten Pringsewu</title>
        <meta name="description" :content="cfg.description" />
    </Head>

    <PublicLayout title="Layanan & Aspirasi Publik">
        <!-- Breadcrumb Bar -->
        <div class="bg-white border-b border-slate-200/80">
            <div class="max-w-7xl mx-auto px-4 sm:px-8 py-3">
                <nav aria-label="Breadcrumb" class="flex items-center flex-wrap gap-1.5 text-xs text-slate-500">
                    <Link href="/" class="inline-flex items-center gap-1 hover:text-[#024425] font-medium transition-colors">
                        <Home class="w-3.5 h-3.5 text-[#006c3a]" />
                        <span>Beranda</span>
                    </Link>
                    <ChevronRight class="w-3.5 h-3.5 text-slate-300 shrink-0" />
                    <span class="font-bold text-[#024425]" aria-current="page">Layanan &amp; Aspirasi</span>
                </nav>
            </div>
        </div>

        <!-- Soft Editorial Header (Motif Tapis Lampung) -->
        <section class="relative overflow-hidden bg-gradient-to-b from-white via-[#F8FAFC] to-[#F8FAFC] border-b border-slate-200/80 py-10 sm:py-14">
            <div
                class="absolute inset-0 bg-cover bg-bottom bg-no-repeat opacity-25 pointer-events-none"
                style="background-image: url('/images/backgrounds/tapis_warta_bg.jpg');"
                aria-hidden="true"
            />
            <div class="relative z-10 max-w-6xl mx-auto px-4 sm:px-8 text-center space-y-3">
                <span class="block text-xs font-extrabold uppercase tracking-[0.16em] text-[#006c3a]">
                    {{ cfg.eyebrow }}
                </span>
                <h1 class="text-2xl sm:text-4xl font-extrabold tracking-tight text-[#024425] leading-tight">
                    {{ cfg.title }}
                </h1>
                <p class="text-sm sm:text-base text-slate-600 max-w-2xl mx-auto leading-relaxed">
                    {{ cfg.description }}
                </p>
            </div>
        </section>

        <!-- Main Content: Dynamic Soft Widgets -->
        <main class="py-12 sm:py-16 bg-[#F8FAFC]">
            <div class="max-w-5xl mx-auto px-4 sm:px-8">
                <div
                    :class="[
                        activeItems.length === 1 ? 'max-w-xl mx-auto grid-cols-1' : 'grid-cols-1 md:grid-cols-2',
                        'grid gap-7 items-stretch',
                    ]"
                >
                    <component
                        :is="item.is_external ? 'a' : Link"
                        v-for="item in activeItems"
                        :key="item.id"
                        :href="item.url"
                        :target="item.is_external ? '_blank' : undefined"
                        :rel="item.is_external ? 'noopener noreferrer' : undefined"
                        :class="[
                            themeStyles(item.theme).cardHover,
                            'group relative bg-white rounded-2xl border border-slate-200/90 shadow-xs hover:shadow-xl hover:-translate-y-1 transition-all duration-300 flex flex-col overflow-hidden',
                        ]"
                    >
                        <div
                            :class="[
                                themeStyles(item.theme).topBg,
                                'relative px-7 pt-8 pb-7 bg-gradient-to-br border-b flex flex-col items-center justify-center min-h-[176px]',
                            ]"
                        >
                            <div
                                :class="[themeStyles(item.theme).glow, 'absolute top-0 right-0 w-36 h-36 rounded-full blur-2xl pointer-events-none']"
                                aria-hidden="true"
                            />
                            <span
                                :class="[
                                    themeStyles(item.theme).badge,
                                    'inline-flex items-center gap-1.5 text-[11px] font-bold tracking-wider uppercase bg-white/90 border px-3 py-1 rounded-full mb-5 shadow-2xs',
                                ]"
                            >
                                <component :is="themeStyles(item.theme).badgeIcon" class="w-3.5 h-3.5" />
                                {{ item.badge }}
                            </span>

                            <div
                                v-if="item.icon_full_logo"
                                :class="[
                                    themeStyles(item.theme).logoBox,
                                    'bg-white/95 px-6 py-4 rounded-xl border shadow-2xs group-hover:scale-[1.03] transition-transform duration-300',
                                ]"
                            >
                                <img
                                    :src="item.icon_path"
                                    :alt="item.title"
                                    class="h-12 sm:h-14 w-auto object-contain mx-auto"
                                />
                            </div>
                            <div
                                v-else
                                :class="[
                                    themeStyles(item.theme).logoBox,
                                    'flex items-center gap-4 bg-white/95 px-6 py-3.5 rounded-xl border shadow-2xs group-hover:scale-[1.03] transition-transform duration-300',
                                ]"
                            >
                                <img
                                    :src="item.icon_path"
                                    :alt="item.title"
                                    class="h-14 w-14 object-contain shrink-0"
                                />
                                <div v-if="item.brand_title || item.brand_subtitle" class="text-left">
                                    <span v-if="item.brand_title" class="block text-xl font-extrabold tracking-tight text-[#024425] leading-none">
                                        {{ item.brand_title }}
                                    </span>
                                    <span v-if="item.brand_subtitle" class="block text-[11px] font-semibold text-[#006c3a] mt-1">
                                        {{ item.brand_subtitle }}
                                    </span>
                                </div>
                            </div>
                        </div>

                        <div class="p-7 flex-1 flex flex-col justify-between space-y-6">
                            <div class="space-y-3">
                                <h2 :class="[themeStyles(item.theme).titleHover, 'text-xl font-extrabold text-slate-900 transition-colors leading-snug']">
                                    {{ item.title }}
                                </h2>
                                <p class="text-sm text-slate-600 leading-relaxed">
                                    {{ item.description }}
                                </p>

                                <ul v-if="item.point_1 || item.point_2" class="pt-1 space-y-2 text-xs text-slate-600">
                                    <li v-if="item.point_1" class="flex items-center gap-2">
                                        <ShieldCheck :class="[themeStyles(item.theme).iconColor, 'w-4 h-4 shrink-0']" />
                                        <span>{{ item.point_1 }}</span>
                                    </li>
                                    <li v-if="item.point_2" class="flex items-center gap-2">
                                        <CheckCircle2 :class="[themeStyles(item.theme).iconColor, 'w-4 h-4 shrink-0']" />
                                        <span>{{ item.point_2 }}</span>
                                    </li>
                                </ul>

                                <div
                                    v-if="item.show_live_ikm_score && props.ikm_summary && props.ikm_summary.total_respondents > 0"
                                    class="pt-1 flex flex-wrap items-center gap-2.5 text-xs"
                                >
                                    <span class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg bg-emerald-50 border border-emerald-200/70 font-bold text-[#024425] tabular-nums">
                                        Skor IKM: {{ Number(props.ikm_summary.ikm_score).toFixed(2) }} ({{ props.ikm_summary.mutu_grade }} • {{ props.ikm_summary.mutu_label }})
                                    </span>
                                    <span class="text-slate-500 font-medium tabular-nums">
                                        {{ props.ikm_summary.total_respondents }} responden terverifikasi
                                    </span>
                                </div>
                            </div>

                            <div class="pt-4 border-t border-slate-100 flex items-center justify-between gap-3">
                                <span class="text-xs font-mono text-slate-400 truncate">{{ item.url_label || item.url }}</span>
                                <span :class="[themeStyles(item.theme).button, 'inline-flex items-center gap-2 px-4 py-2.5 rounded-xl text-white text-xs font-bold shadow-xs transition-colors shrink-0']">
                                    <span>{{ item.button_label }}</span>
                                    <ExternalLink v-if="item.is_external" class="w-3.5 h-3.5" />
                                    <ArrowRight v-else class="w-3.5 h-3.5 group-hover:translate-x-0.5 transition-transform" />
                                </span>
                            </div>
                        </div>
                    </component>
                </div>
            </div>
        </main>
    </PublicLayout>
</template>
