<template>
    <div class="about-page">
        <div class="about-hero">
            <div class="hero-bg">
                <div class="hero-circle hero-circle-1"></div>
                <div class="hero-circle hero-circle-2"></div>
                <div class="hero-circle hero-circle-3"></div>
                <div class="hero-wave"></div>
            </div>
            <div class="hero-content">
                <div class="logo-ring">
                    <div class="logo-inner">
                        <n-icon :component="CubeOutline" size="28" color="#fff" />
                    </div>
                </div>
                <h1 class="hero-title">{{ appInfo.app_name || '库存管理系统' }}</h1>
                <p class="hero-desc">轻量级桌面端库存管理工具 · 高效 · 安全 · 跨平台</p>
                <div class="hero-badges">
                    <span class="badge badge-green">v1.0.0</span>
                    <span class="badge badge-blue">Tauri 2</span>
                    <span class="badge badge-purple">Vue 3</span>
                    <span class="badge badge-orange">开源</span>
                </div>
            </div>
        </div>

        <div class="content-wrap">
            <div class="section-card card-features">
                <div class="section-header">
                    <div class="section-icon-wrap gradient-green">
                        <n-icon :component="StatsChartOutline" size="18" color="#fff" />
                    </div>
                    <span class="section-title">核心功能</span>
                </div>
                <div class="feature-grid">
                    <div class="feature-item" v-for="(feat, i) in features" :key="feat.label" :style="{ animationDelay: i * 60 + 'ms' }">
                        <div class="feature-icon-box" :class="feat.color">
                            <n-icon :component="feat.icon" size="16" />
                        </div>
                        <span class="feature-label">{{ feat.label }}</span>
                    </div>
                </div>
            </div>

            <div class="section-card card-tech">
                <div class="section-header">
                    <div class="section-icon-wrap gradient-blue">
                        <n-icon :component="ConstructOutline" size="18" color="#fff" />
                    </div>
                    <span class="section-title">技术栈</span>
                </div>
                <div class="tech-grid">
                    <div class="tech-item" v-for="(tech, i) in techStack" :key="tech.name" :style="{ animationDelay: i * 60 + 'ms' }">
                        <span class="tech-emoji">{{ tech.emoji }}</span>
                        <div class="tech-text">
                            <span class="tech-name">{{ tech.name }}</span>
                            <span class="tech-desc">{{ tech.desc }}</span>
                        </div>
                    </div>
                </div>
            </div>

            <div class="section-card card-contact">
                <div class="section-header">
                    <div class="section-icon-wrap gradient-purple">
                        <n-icon :component="BusinessOutline" size="18" color="#fff" />
                    </div>
                    <span class="section-title">{{ appInfo.company_name || '公司信息' }}</span>
                </div>
                <div class="contact-list">
                    <div class="contact-item" v-for="contact in companyContacts" :key="contact.label">
                        <div class="contact-icon-box">
                            <n-icon :component="contact.icon" size="16" />
                        </div>
                        <div class="contact-text">
                            <span class="contact-label">{{ contact.label }}</span>
                            <span class="contact-value">{{ contact.value }}</span>
                        </div>
                    </div>
                </div>
            </div>

           <!--- <div class="section-card card-support">
                <div class="section-header">
                    <div class="section-icon-wrap gradient-pink">
                        <n-icon :component="HeartOutline" size="18" color="#fff" />
                    </div>
                    <span class="section-title">支持作者</span>
                </div>
                <p class="tip-text">觉得有帮助？欢迎打赏支持 ❤️</p>
                <div class="qrcode-row">
                    <div class="qrcode-card wechat">
                        <div class="qrcode-img-box">
                            <img :src="wechatQr" alt="微信打赏" class="qrcode-img" />
                        </div>
                        <div class="qrcode-footer">
                            <n-icon :component="ChatbubbleOutline" size="14" />
                            <span>微信打赏</span>
                        </div>
                    </div>
                    <div class="qrcode-card alipay">
                        <div class="qrcode-img-box">
                            <img :src="alipayQr" alt="支付宝打赏" class="qrcode-img" />
                        </div>
                        <div class="qrcode-footer">
                            <n-icon :component="WalletOutline" size="14" />
                            <span>支付宝打赏</span>
                        </div>
                    </div>
                </div>
            </div>--->
        </div>

        <div class="footer-bar">
            <span>© {{ currentYear }} 库存管理系统</span>
            <span class="footer-dot">·</span>
            <span>基于 Tauri + Vue 3 构建</span>
        </div>
    </div>
</template>

<script setup>
import { computed, ref, onMounted } from 'vue'
import {
    CubeOutline,
    FolderOutline,
    LocationOutline,
    SwapHorizontalOutline,
    SearchOutline,
    StatsChartOutline,
    MailOutline,
    ConstructOutline,
    HeartOutline,
    ChatbubbleOutline,
    WalletOutline,
    LogoGithub,
    BusinessOutline,
    CallOutline,
    GlobeOutline
} from '@vicons/ionicons5'
import { getAppSettings } from '../api/stock'

const wechatQr = '/wechat.jpg'
const alipayQr = '/alipay.jpg'

const currentYear = computed(() => new Date().getFullYear())

const appInfo = ref({
    app_name: '库存管理系统',
    company_name: '',
    company_address: '',
    company_phone: '',
    company_email: '',
    company_website: ''
})

const companyContacts = computed(() => {
    const list = []
    if (appInfo.value.company_name) list.push({ icon: BusinessOutline, label: '公司', value: appInfo.value.company_name })
    if (appInfo.value.company_address) list.push({ icon: LocationOutline, label: '地址', value: appInfo.value.company_address })
    if (appInfo.value.company_phone) list.push({ icon: CallOutline, label: '电话', value: appInfo.value.company_phone })
    if (appInfo.value.company_email) list.push({ icon: MailOutline, label: '邮箱', value: appInfo.value.company_email })
    if (appInfo.value.company_website) list.push({ icon: GlobeOutline, label: '网站', value: appInfo.value.company_website })
    if (!list.length) {
        list.push({ icon: MailOutline, label: '邮箱', value: '39035183@qq.com' })
        list.push({ icon: LogoGithub, label: 'GitHub', value: 'github.com/xzhq8' })
    }
    return list
})

onMounted(async () => {
    try {
        const s = await getAppSettings()
        appInfo.value = {
            app_name: s.app_name || '库存管理系统',
            company_name: s.company_name || '',
            company_address: s.company_address || '',
            company_phone: s.company_phone || '',
            company_email: s.company_email || '',
            company_website: s.company_website || ''
        }
    } catch {}
})

const features = [
    { icon: CubeOutline, label: '商品信息管理', color: 'c-green' },
    { icon: FolderOutline, label: '分类与单位', color: 'c-blue' },
    { icon: LocationOutline, label: '库房位置管理', color: 'c-purple' },
    { icon: SwapHorizontalOutline, label: '入库出库操作', color: 'c-orange' },
    { icon: SearchOutline, label: '库存查询统计', color: 'c-pink' },
    { icon: StatsChartOutline, label: '数据可视化', color: 'c-teal' }
]

const techStack = [
    { name: 'Tauri 2.x', desc: '桌面应用框架', emoji: '🦀' },
    { name: 'Vue 3', desc: '前端框架', emoji: '💚' },
    { name: 'Naive UI', desc: 'UI 组件库', emoji: '🎨' },
    { name: 'ECharts', desc: '图表引擎', emoji: '📊' },
    { name: 'Rust', desc: '后端语言', emoji: '⚙️' },
    { name: 'SQLite', desc: '本地数据库', emoji: '🗄️' }
]

</script>

<style scoped>
.about-page {
    height: 100%;
    overflow-y: auto;
    background: var(--c-bg);
}

.about-hero {
    position: relative;
    padding: 44px 24px 36px;
    text-align: center;
    overflow: hidden;
}

.hero-bg {
    position: absolute;
    inset: 0;
    background: linear-gradient(135deg, var(--c-primary) 0%, color-mix(in srgb, var(--c-primary) 50%, #000) 100%);
}

.hero-circle {
    position: absolute;
    border-radius: 50%;
    background: #fff;
}

.hero-circle-1 {
    width: 260px;
    height: 260px;
    top: -80px;
    right: -60px;
    opacity: 0.06;
}

.hero-circle-2 {
    width: 140px;
    height: 140px;
    bottom: -40px;
    left: -30px;
    opacity: 0.08;
}

.hero-circle-3 {
    width: 80px;
    height: 80px;
    top: 20px;
    left: 40%;
    opacity: 0.04;
}

.hero-wave {
    position: absolute;
    bottom: -1px;
    left: 0;
    right: 0;
    height: 24px;
    background: var(--c-bg);
    clip-path: ellipse(55% 100% at 50% 100%);
}

.hero-content {
    position: relative;
    z-index: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 8px;
}

.logo-ring {
    width: 68px;
    height: 68px;
    border-radius: 50%;
    border: 2px solid rgba(255, 255, 255, 0.2);
    display: flex;
    align-items: center;
    justify-content: center;
    margin-bottom: 4px;
    box-shadow: 0 4px 20px rgba(0, 0, 0, 0.15);
}

.logo-inner {
    width: 48px;
    height: 48px;
    border-radius: 50%;
    background: rgba(255, 255, 255, 0.18);
    display: flex;
    align-items: center;
    justify-content: center;
    backdrop-filter: blur(8px);
}

.hero-title {
    margin: 0;
    font-size: 22px;
    font-weight: 700;
    color: #fff;
    letter-spacing: 1px;
    text-shadow: 0 2px 8px rgba(0, 0, 0, 0.15);
}

.hero-desc {
    margin: 0;
    font-size: 12px;
    color: rgba(255, 255, 255, 0.65);
    letter-spacing: 0.5px;
}

.hero-badges {
    display: flex;
    gap: 6px;
    margin-top: 6px;
}

.badge {
    font-size: 10px;
    padding: 3px 10px;
    border-radius: 12px;
    font-weight: 600;
    letter-spacing: 0.3px;
    backdrop-filter: blur(4px);
}

.badge-green {
    background: rgba(99, 226, 183, 0.35);
    color: #b8f5df;
    border: 1px solid rgba(99, 226, 183, 0.5);
}

.badge-blue {
    background: rgba(112, 184, 255, 0.35);
    color: #c2e0ff;
    border: 1px solid rgba(112, 184, 255, 0.5);
}

.badge-purple {
    background: rgba(167, 139, 250, 0.35);
    color: #dcd4fe;
    border: 1px solid rgba(167, 139, 250, 0.5);
}

.badge-orange {
    background: rgba(240, 160, 32, 0.35);
    color: #fde0a0;
    border: 1px solid rgba(240, 160, 32, 0.5);
}

.content-wrap {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 14px;
    padding: 0 20px 12px;
}

.section-card {
    background: var(--c-bg-card);
    border-radius: var(--radius-lg);
    padding: 18px;
    box-shadow: var(--shadow-sm);
    border: 1px solid var(--c-border);
    transition: box-shadow var(--transition-base);
}

.section-card:hover {
    box-shadow: var(--shadow-md);
}

.section-header {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-bottom: 14px;
}

.section-icon-wrap {
    width: 28px;
    height: 28px;
    border-radius: var(--radius-md);
    display: flex;
    align-items: center;
    justify-content: center;
}

.gradient-green {
    background: linear-gradient(135deg, #18a058, #36ad6a);
}

.gradient-blue {
    background: linear-gradient(135deg, #2080f0, #70b8ff);
}

.gradient-purple {
    background: linear-gradient(135deg, #8b5cf6, #a78bfa);
}

.gradient-pink {
    background: linear-gradient(135deg, #e88080, #f0a020);
}

.section-title {
    font-size: 14px;
    font-weight: 600;
    color: var(--c-text-base);
}

.feature-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
}

.feature-item {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 8px 10px;
    border-radius: var(--radius-md);
    background: var(--c-bg);
    border: 1px solid var(--c-border);
    transition: all var(--transition-fast);
}

.feature-item:hover {
    border-color: var(--c-primary);
    background: var(--c-primary-faded);
}

.feature-icon-box {
    width: 26px;
    height: 26px;
    border-radius: 6px;
    display: flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
    font-size: 12px;
}

.feature-icon-box.c-green { background: rgba(24, 160, 88, 0.12); color: #18a058; }
.feature-icon-box.c-blue { background: rgba(32, 128, 240, 0.12); color: #2080f0; }
.feature-icon-box.c-purple { background: rgba(139, 92, 246, 0.12); color: #8b5cf6; }
.feature-icon-box.c-orange { background: rgba(240, 160, 32, 0.12); color: #f0a020; }
.feature-icon-box.c-pink { background: rgba(216, 48, 80, 0.12); color: #d03050; }
.feature-icon-box.c-teal { background: rgba(0, 180, 180, 0.12); color: #00b4b4; }

.feature-label {
    font-size: 12px;
    color: var(--c-text-base);
    font-weight: 500;
}

.tech-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
}

.tech-item {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 8px 10px;
    border-radius: var(--radius-md);
    background: var(--c-bg);
    border: 1px solid var(--c-border);
    transition: all var(--transition-fast);
}

.tech-item:hover {
    border-color: var(--c-primary);
    background: var(--c-primary-faded);
}

.tech-emoji {
    font-size: 16px;
    flex-shrink: 0;
}

.tech-text {
    display: flex;
    flex-direction: column;
    gap: 1px;
}

.tech-name {
    font-size: 12px;
    font-weight: 600;
    color: var(--c-text-base);
}

.tech-desc {
    font-size: 10px;
    color: var(--c-text-tertiary);
}

.contact-list {
    display: flex;
    flex-direction: column;
    gap: 8px;
}

.contact-item {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 10px 12px;
    border-radius: var(--radius-md);
    background: var(--c-bg);
    border: 1px solid var(--c-border);
    transition: all var(--transition-fast);
}

.contact-item:hover {
    border-color: var(--c-primary);
}

.contact-icon-box {
    width: 28px;
    height: 28px;
    border-radius: 6px;
    background: var(--c-primary-faded);
    display: flex;
    align-items: center;
    justify-content: center;
    color: var(--c-primary);
    flex-shrink: 0;
}

.contact-text {
    display: flex;
    flex-direction: column;
    gap: 1px;
}

.contact-label {
    font-size: 10px;
    color: var(--c-text-tertiary);
}

.contact-value {
    font-size: 12px;
    color: var(--c-text-base);
    font-weight: 500;
}

.tip-text {
    margin: 0 0 12px;
    font-size: 12px;
    color: var(--c-text-secondary);
    text-align: center;
}

.qrcode-row {
    display: flex;
    justify-content: center;
    gap: 16px;
}

.qrcode-card {
    display: flex;
    flex-direction: column;
    align-items: center;
    border-radius: var(--radius-lg);
    overflow: hidden;
    border: 1px solid var(--c-border);
    background: var(--c-bg);
    transition: all var(--transition-base);
}

.qrcode-card:hover {
    box-shadow: var(--shadow-md);
    transform: translateY(-2px);
}

.qrcode-card.wechat .qrcode-footer {
    color: #07c160;
}

.qrcode-card.alipay .qrcode-footer {
    color: #1677ff;
}

.qrcode-img-box {
    width: 130px;
    height: 130px;
    display: flex;
    align-items: center;
    justify-content: center;
    background: #fff;
}

.qrcode-img {
    width: 100%;
    height: 100%;
    object-fit: contain;
}

.qrcode-footer {
    display: flex;
    align-items: center;
    gap: 4px;
    padding: 6px 0;
    font-size: 11px;
    font-weight: 600;
}

.footer-bar {
    text-align: center;
    padding: 10px 20px 14px;
    font-size: 11px;
    color: var(--c-text-tertiary);
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
}

.footer-dot {
    opacity: 0.4;
}
</style>
