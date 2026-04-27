// Заглушка main-сервера для локальной разработки.
// Возвращает хардкодные успешные ответы — без реальной аутентификации и проверки лицензии.
//
// Запуск: go run .
package main

import (
	"log"
	"net/http"
)

func main() {
	mux := http.NewServeMux()

	mux.HandleFunc("POST /v1/auth/init", handleAuthInit)
	mux.HandleFunc("GET /v1/updates/rules/{name}", handleRuleDownload)

	addr := ":8080"
	log.Printf("stub server listening on %s", addr)
	log.Fatal(http.ListenAndServe(addr, mux))
}