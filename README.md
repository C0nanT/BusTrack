# Bus Track (POC)

**Acompanhamento de ônibus em tempo real com histórico de atrasos: previsões da Mobilibus, coleta automática e análise de pontualidade por linha e horário.**

![Rust](https://img.shields.io/badge/Rust-2024-000000?logo=rust&logoColor=white)
![Laravel for Rust](https://img.shields.io/badge/Laravel%20for%20Rust-0.2-FF2D20?logo=laravel&logoColor=white)
![React](https://img.shields.io/badge/React-19-61DAFB?logo=react&logoColor=black)
![TypeScript](https://img.shields.io/badge/TypeScript-5.9-3178C6?logo=typescript&logoColor=white)
![Tailwind CSS](https://img.shields.io/badge/Tailwind-4-06B6D4?logo=tailwindcss&logoColor=white)
![PostgreSQL](https://img.shields.io/badge/PostgreSQL-17-4169E1?logo=postgresql&logoColor=white)
![Docker](https://img.shields.io/badge/Docker-Compose-2496ED?logo=docker&logoColor=white)
![Status](https://img.shields.io/badge/status-POC-orange)

## O que o projeto faz

- **Chegadas ao vivo.** Mostra quando os próximos ônibus chegam em cada ponto cadastrado, separando o que é previsão ao vivo do que é só horário de tabela.
- **Mapa da viagem.** Mostra o trajeto e a posição do ônibus selecionado num mapa vetorial.
- **Coleta automática.** Um agendador consulta a Mobilibus a cada minuto e guarda as previsões e as passagens no Postgres.
- **Análise de atrasos.** Resumo por linha, faixas de 15 minutos com a pontualidade de cada uma, mediana do atraso por semana e quanto o ao vivo errou em relação à passagem real.

## Stack

| Área | Tecnologia |
| --- | --- |
| Backend | Rust (edição 2024) com Laravel for Rust 0.2 |
| Frontend | Inertia v3, React 19, TypeScript, Tailwind CSS 4, Vite Plus |
| Mapas e gráficos | Leaflet, MapLibre GL (base OpenFreeMap), Recharts |
| Banco de dados | PostgreSQL 17 |
| Filas e agendamento | Fila e agendador do Laravel for Rust (`queue:work`, `schedule:work`) |
| Fonte de dados | API da Mobilibus |
| Infra | Docker Compose (web, fila, agendador, migrações e Postgres) |

## Como rodar

```bash
cp .env.example .env

# Desenvolvimento, com hot reload (padrão do .env.example: COMPOSE_FILE=compose.dev.yaml)
docker compose up -d --remove-orphans

# Produção
docker compose -f compose.yaml up -d --build --remove-orphans
```

O app fica em `http://localhost:8000` (e na rede local, para abrir pelo celular).

Testes:

```bash
cargo test
npm run types:check
```

## Próximos passos

- **Backup do Postgres.** Dump diário do banco para fora do Docker.
- **"Hora de sair".** Tempo de caminhada até cada ponto, para o card mostrar "saia em 3 min".
- **Confiança da previsão no card.** Usar o histórico para dizer "costuma atrasar ~4 min neste horário".
- **Aviso quando a coleta para.** Alerta (por exemplo no Telegram) quando a coleta automática não roda.

Mais para frente:

- Notificação push ("seu ônibus está a 5 min") e acesso fora da rede de casa, com login.
- Linhas metropolitanas, quando houver fonte de dados confiável.
- Detecção de ônibus fantasma e de ônibus que passou adiantado.
- Atraso cruzado com dia da semana e clima.
- Combinação de linhas para o mesmo trajeto e modo volta (ponto padrão conforme o horário).
- Previsão offline pelo histórico quando a Mobilibus cair.
- Painel de saúde da coleta e limpeza de dados antigos.

## Licença

MIT.
