package main

import (
	"encoding/json"
	"net/http"
)

func handleAuthInit(w http.ResponseWriter, r *http.Request) {
	// В продакшне: проверить app_hmac, лицензию, rate-limit по app_id.
	// Заглушка: всегда возвращает успех с тестовой конфигурацией.

	resp := map[string]any{
		"token": "stub-bearer-token",
		"proxy_config": map[string]any{
			"server": "127.0.0.1",
			"port":   443,
			"protocol": map[string]any{
				"type":        "vless-xtls-reality",
				"uuid":        "00000000-0000-0000-0000-000000000000",
				"flow":        "xtls-rprx-vision",
				"server_name": "www.microsoft.com",
				"public_key":  "stub_public_key",
				"short_id":    "00000000",
				"fingerprint": "chrome",
			},
		},
		"update_manifest": map[string]any{
			"config_version": "2024-01-01",
			"rules":          []any{},
			"domain_pool":    nil,
		},
	}

	w.Header().Set("Content-Type", "application/json")
	json.NewEncoder(w).Encode(resp)
}

func handleRuleDownload(w http.ResponseWriter, r *http.Request) {
	name := r.PathValue("name")
	http.Error(w, "rule not found in stub: "+name, http.StatusNotFound)
}