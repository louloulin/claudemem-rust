/**
 * Settings Management Module
 * Handles user preferences and configuration
 */

// Default settings
const DEFAULT_SETTINGS = {
    // API Configuration
    api: {
        baseUrl: 'http://localhost:3000',
        apiKey: ''
    },
    // AI Provider settings
    provider: {
        default: 'claude',
        model: 'claude-3-opus-20240229'
    },
    // Display settings
    display: {
        theme: 'light',
        pageSize: 20
    }
};

// Settings storage key
const SETTINGS_KEY = 'claudemem_settings';

/**
 * Settings Manager Class
 */
class SettingsManager {
    constructor() {
        this.settings = this.load();
        this.init();
    }

    /**
     * Initialize settings UI
     */
    init() {
        this.bindEvents();
        this.loadSettingsToUI();
    }

    /**
     * Load settings from localStorage
     */
    load() {
        try {
            const stored = localStorage.getItem(SETTINGS_KEY);
            if (stored) {
                return { ...DEFAULT_SETTINGS, ...JSON.parse(stored) };
            }
        } catch (e) {
            console.error('Failed to load settings:', e);
        }
        return { ...DEFAULT_SETTINGS };
    }

    /**
     * Save settings to localStorage
     */
    save() {
        try {
            localStorage.setItem(SETTINGS_KEY, JSON.stringify(this.settings));
            return true;
        } catch (e) {
            console.error('Failed to save settings:', e);
            return false;
        }
    }

    /**
     * Load settings values into UI elements
     */
    loadSettingsToUI() {
        // API settings
        const apiUrl = document.getElementById('setting-api-url');
        const apiKey = document.getElementById('setting-api-key');
        if (apiUrl) apiUrl.value = this.settings.api.baseUrl;
        if (apiKey) apiKey.value = this.settings.api.apiKey;

        // Provider settings
        const provider = document.getElementById('setting-provider');
        const model = document.getElementById('setting-model');
        if (provider) provider.value = this.settings.provider.default;
        if (model) model.value = this.settings.provider.model;

        // Display settings
        const theme = document.getElementById('setting-theme');
        const pageSize = document.getElementById('setting-page-size');
        if (theme) theme.value = this.settings.display.theme;
        if (pageSize) pageSize.value = this.settings.display.pageSize;
    }

    /**
     * Read settings values from UI elements
     */
    readSettingsFromUI() {
        // API settings
        const apiUrl = document.getElementById('setting-api-url');
        const apiKey = document.getElementById('setting-api-key');
        if (apiUrl) this.settings.api.baseUrl = apiUrl.value;
        if (apiKey) this.settings.api.apiKey = apiKey.value;

        // Provider settings
        const provider = document.getElementById('setting-provider');
        const model = document.getElementById('setting-model');
        if (provider) this.settings.provider.default = provider.value;
        if (model) this.settings.provider.model = model.value;

        // Display settings
        const theme = document.getElementById('setting-theme');
        const pageSize = document.getElementById('setting-page-size');
        if (theme) this.settings.display.theme = theme.value;
        if (pageSize) this.settings.display.pageSize = parseInt(pageSize.value);
    }

    /**
     * Bind event listeners
     */
    bindEvents() {
        // Save button
        const saveBtn = document.getElementById('btn-save-settings');
        if (saveBtn) {
            saveBtn.addEventListener('click', () => this.handleSave());
        }

        // Reset button
        const resetBtn = document.getElementById('btn-reset-settings');
        if (resetBtn) {
            resetBtn.addEventListener('click', () => this.handleReset());
        }

        // Export button
        const exportBtn = document.getElementById('btn-export-settings');
        if (exportBtn) {
            exportBtn.addEventListener('click', () => this.handleExport());
        }

        // Import button
        const importBtn = document.getElementById('btn-import-settings');
        if (importBtn) {
            importBtn.addEventListener('click', () => this.handleImport());
        }
    }

    /**
     * Handle save button click
     */
    handleSave() {
        this.readSettingsFromUI();
        if (this.save()) {
            this.showNotification('Settings saved successfully!', 'success');
            this.applyTheme();
        } else {
            this.showNotification('Failed to save settings.', 'error');
        }
    }

    /**
     * Handle reset button click
     */
    handleReset() {
        if (confirm('Are you sure you want to reset all settings to defaults?')) {
            this.settings = { ...DEFAULT_SETTINGS };
            this.save();
            this.loadSettingsToUI();
            this.applyTheme();
            this.showNotification('Settings reset to defaults.', 'success');
        }
    }

    /**
     * Handle export button click
     */
    handleExport() {
        const dataStr = JSON.stringify(this.settings, null, 2);
        const dataBlob = new Blob([dataStr], { type: 'application/json' });
        const url = URL.createObjectURL(dataBlob);
        const link = document.createElement('a');
        link.href = url;
        link.download = 'claudemem-settings.json';
        document.body.appendChild(link);
        link.click();
        document.body.removeChild(link);
        URL.revokeObjectURL(url);
        this.showNotification('Settings exported successfully!', 'success');
    }

    /**
     * Handle import button click
     */
    handleImport() {
        const input = document.createElement('input');
        input.type = 'file';
        input.accept = '.json';
        input.onchange = (e) => {
            const file = e.target.files[0];
            if (file) {
                const reader = new FileReader();
                reader.onload = (event) => {
                    try {
                        const imported = JSON.parse(event.target.result);
                        this.settings = { ...DEFAULT_SETTINGS, ...imported };
                        this.save();
                        this.loadSettingsToUI();
                        this.applyTheme();
                        this.showNotification('Settings imported successfully!', 'success');
                    } catch (err) {
                        this.showNotification('Failed to import settings: ' + err.message, 'error');
                    }
                };
                reader.readAsText(file);
            }
        };
        input.click();
    }

    /**
     * Apply theme setting
     */
    applyTheme() {
        const theme = this.settings.display.theme;
        document.body.classList.remove('theme-light', 'theme-dark');
        if (theme === 'auto') {
            const prefersDark = window.matchMedia('(prefers-color-scheme: dark)').matches;
            document.body.classList.add(prefersDark ? 'theme-dark' : 'theme-light');
        } else {
            document.body.classList.add(`theme-${theme}`);
        }
    }

    /**
     * Show notification
     */
    showNotification(message, type = 'info') {
        const notification = document.createElement('div');
        notification.className = `notification notification-${type}`;
        notification.textContent = message;
        document.body.appendChild(notification);
        setTimeout(() => {
            notification.classList.add('fade-out');
            setTimeout(() => document.body.removeChild(notification), 300);
        }, 3000);
    }

    /**
     * Get a setting value
     */
    get(path) {
        const keys = path.split('.');
        let value = this.settings;
        for (const key of keys) {
            if (value === undefined) return undefined;
            value = value[key];
        }
        return value;
    }

    /**
     * Set a setting value
     */
    set(path, value) {
        const keys = path.split('.');
        let target = this.settings;
        for (let i = 0; i < keys.length - 1; i++) {
            if (target[keys[i]] === undefined) {
                target[keys[i]] = {};
            }
            target = target[keys[i]];
        }
        target[keys[keys.length - 1]] = value;
        this.save();
    }
}

// Initialize settings manager when DOM is ready
let settingsManager;
if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', () => {
        settingsManager = new SettingsManager();
    });
} else {
    settingsManager = new SettingsManager();
}

// Export for use in other scripts
window.SettingsManager = SettingsManager;
window.settingsManager = settingsManager;
