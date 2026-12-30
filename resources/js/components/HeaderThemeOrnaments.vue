<script setup lang="ts">
defineProps<{
    themeKey: string;
    showOrnaments?: boolean;
}>();
</script>

<template>
    <div
        v-if="showOrnaments && themeKey !== 'default'"
        class="pointer-events-none select-none absolute inset-0 overflow-hidden"
        aria-hidden="true"
    >
        <!-- IDUL FITRI: Ketupat & Bulan Sabit Emas Halus -->
        <template v-if="themeKey === 'idul_fitri'">
            <svg class="absolute -left-2 top-0 h-full w-28 opacity-25 text-amber-500" viewBox="0 0 120 80" fill="none">
                <line x1="28" y1="0" x2="28" y2="20" stroke="currentColor" stroke-width="1.5" />
                <polygon points="28,20 44,36 28,52 12,36" fill="#059669" fill-opacity="0.35" stroke="currentColor" stroke-width="1.5" />
                <line x1="20" y1="28" x2="36" y2="44" stroke="currentColor" stroke-width="1" />
                <line x1="36" y1="28" x2="20" y2="44" stroke="currentColor" stroke-width="1" />
                <line x1="72" y1="0" x2="72" y2="14" stroke="currentColor" stroke-width="1.2" />
                <polygon points="72,14 84,26 72,38 60,26" fill="#D97706" fill-opacity="0.3" stroke="currentColor" stroke-width="1.2" />
            </svg>
            <svg class="absolute right-2 top-0 h-full w-28 opacity-25 text-emerald-700" viewBox="0 0 120 80" fill="none">
                <path d="M84 14a18 18 0 1 0 18 28 14 14 0 1 1-18-28Z" fill="#D97706" fill-opacity="0.55" />
                <circle cx="96" cy="20" r="2.2" fill="#D97706" />
                <circle cx="62" cy="18" r="1.8" fill="#059669" />
            </svg>
        </template>

        <!-- RAMADHAN: Lentera Fanoos & Bintang -->
        <template v-else-if="themeKey === 'ramadhan'">
            <svg class="absolute left-1 top-0 h-full w-28 opacity-25 text-amber-500" viewBox="0 0 120 80" fill="none">
                <line x1="30" y1="0" x2="30" y2="18" stroke="currentColor" stroke-width="1.5" />
                <path d="M22 24 L30 17 L38 24 L36 46 L24 46 Z" fill="#F59E0B" fill-opacity="0.35" stroke="currentColor" stroke-width="1.5" />
                <line x1="74" y1="0" x2="74" y2="12" stroke="currentColor" stroke-width="1.2" />
                <path d="M68 18 L74 12 L80 18 L78 34 L70 34 Z" fill="#10B981" fill-opacity="0.3" stroke="currentColor" stroke-width="1.2" />
            </svg>
            <svg class="absolute right-2 top-0 h-full w-28 opacity-25 text-amber-600" viewBox="0 0 120 80" fill="none">
                <path d="M80 12a17 17 0 1 0 17 27 13 13 0 1 1-17-27Z" fill="currentColor" fill-opacity="0.5" />
                <circle cx="95" cy="18" r="2" fill="currentColor" />
            </svg>
        </template>

        <!-- HUT KEMERDEKAAN RI: Pita Merah Putih Elegan -->
        <template v-else-if="themeKey === 'kemerdekaan'">
            <svg class="absolute left-0 top-0 h-full w-36 opacity-20" viewBox="0 0 160 80" fill="none">
                <path d="M0 0 L110 0 Q70 28 35 80 L0 80 Z" fill="#DC2626" />
                <path d="M110 0 L132 0 Q92 32 58 80 L35 80 Z" fill="#F59E0B" fill-opacity="0.4" />
            </svg>
            <svg class="absolute right-0 top-0 h-full w-36 opacity-20" viewBox="0 0 160 80" fill="none">
                <path d="M160 0 L50 0 Q90 28 125 80 L160 80 Z" fill="#DC2626" />
                <path d="M50 0 L28 0 Q68 32 102 80 L125 80 Z" fill="#F59E0B" fill-opacity="0.4" />
            </svg>
        </template>

        <!-- HUT PRINGSEWU: Motif Tapis Lampung Emas Halus -->
        <template v-else-if="themeKey === 'hut_pringsewu'">
            <div
                class="absolute inset-0 opacity-[0.09] bg-repeat-x bg-center"
                style="background-image: url('/images/backgrounds/tapis_warta_bg.jpg'); background-size: auto 100%;"
            />
            <div class="absolute inset-x-0 bottom-0 h-[2px] bg-gradient-to-r from-[#024425] via-amber-400 to-[#024425] opacity-70" />
        </template>

        <!-- NATAL: Kepingan Salju & Bintang -->
        <template v-else-if="themeKey === 'natal'">
            <svg class="absolute left-2 top-1 h-full w-32 opacity-25 text-emerald-700" viewBox="0 0 120 80" fill="none">
                <g stroke="currentColor" stroke-width="1.5">
                    <line x1="28" y1="14" x2="28" y2="46" />
                    <line x1="12" y1="30" x2="44" y2="30" />
                    <line x1="17" y1="19" x2="39" y2="41" />
                    <line x1="39" y1="19" x2="17" y2="41" />
                </g>
                <circle cx="76" cy="24" r="7" fill="#DC2626" fill-opacity="0.35" />
            </svg>
            <svg class="absolute right-2 top-1 h-full w-32 opacity-25 text-red-700" viewBox="0 0 120 80" fill="none">
                <g stroke="currentColor" stroke-width="1.5">
                    <line x1="88" y1="14" x2="88" y2="46" />
                    <line x1="72" y1="30" x2="104" y2="30" />
                    <line x1="77" y1="19" x2="99" y2="41" />
                    <line x1="99" y1="19" x2="77" y2="41" />
                </g>
                <circle cx="44" cy="26" r="6" fill="#059669" fill-opacity="0.35" />
            </svg>
        </template>

        <!-- TAHUN BARU: Percikan Bintang & Kembang Api Emas -->
        <template v-else-if="themeKey === 'tahun_baru'">
            <svg class="absolute left-2 top-0 h-full w-32 opacity-30 text-amber-500" viewBox="0 0 120 80" fill="none">
                <g stroke="currentColor" stroke-width="1.5" stroke-linecap="round">
                    <line x1="32" y1="12" x2="32" y2="26" />
                    <line x1="32" y1="42" x2="32" y2="56" />
                    <line x1="10" y1="34" x2="24" y2="34" />
                    <line x1="40" y1="34" x2="54" y2="34" />
                    <line x1="17" y1="19" x2="26" y2="28" />
                    <line x1="38" y1="40" x2="47" y2="49" />
                    <line x1="47" y1="19" x2="38" y2="28" />
                    <line x1="26" y1="40" x2="17" y2="49" />
                </g>
            </svg>
            <svg class="absolute right-2 top-0 h-full w-32 opacity-30 text-indigo-700" viewBox="0 0 120 80" fill="none">
                <circle cx="88" cy="28" r="14" stroke="#F59E0B" stroke-width="1.5" stroke-dasharray="3 4" />
                <circle cx="88" cy="28" r="3" fill="#F59E0B" />
                <circle cx="52" cy="20" r="2.5" fill="#F59E0B" />
            </svg>
        </template>

        <!-- IMLEK: Lampion Merah & Emas -->
        <template v-else-if="themeKey === 'imlek'">
            <svg class="absolute left-2 top-0 h-full w-28 opacity-30" viewBox="0 0 120 80" fill="none">
                <line x1="30" y1="0" x2="30" y2="16" stroke="#B45309" stroke-width="1.5" />
                <ellipse cx="30" cy="32" rx="14" ry="16" fill="#DC2626" fill-opacity="0.6" stroke="#F59E0B" stroke-width="1.5" />
                <line x1="30" y1="48" x2="30" y2="62" stroke="#F59E0B" stroke-width="2" />
            </svg>
            <svg class="absolute right-2 top-0 h-full w-28 opacity-30" viewBox="0 0 120 80" fill="none">
                <line x1="88" y1="0" x2="88" y2="16" stroke="#B45309" stroke-width="1.5" />
                <ellipse cx="88" cy="32" rx="14" ry="16" fill="#DC2626" fill-opacity="0.6" stroke="#F59E0B" stroke-width="1.5" />
                <line x1="88" y1="48" x2="88" y2="62" stroke="#F59E0B" stroke-width="2" />
            </svg>
        </template>
    </div>
</template>
