# Veritas Signum Backend

Backend em Rust para o sistema de Prova de Existência (PoE). Ancora hashes de arquivos na blockchain Bitcoin usando Árvores de Merkle.

## Stack Tecnológica

- **Linguagem**: Rust
- **Framework Web**: Axum
- **Banco de Dados**: MongoDB
- **Blockchain**: Bitcoin Core (Regtest/Testnet)
- **Criptografia**: SHA-256, Merkle Trees

## 🛠️ Como Rodar

### 1. Pré-requisitos
- Docker e Docker Compose
- Rust (opcional, se quiser rodar fora do Docker)

### 2. Iniciar Infraestrutura
Suba o MongoDB e o Bitcoin Core:
```bash
docker-compose up -d
```

### 3. Configurar Bitcoin (Regtest)
Para o worker funcionar, a carteira precisa de fundos. Execute:
```bash
# Criar carteira
docker exec veritas_bitcoin bitcoin-cli -regtest -rpcuser=admin -rpcpassword=password createwallet "miner"

# Minerar blocos (gerar fundos)
docker exec veritas_bitcoin bitcoin-cli -regtest -rpcuser=admin -rpcpassword=password -rpcwallet=miner generatetoaddress 101 $(docker exec veritas_bitcoin bitcoin-cli -regtest -rpcuser=admin -rpcpassword=password -rpcwallet=miner getnewaddress)
```

### 4. Rodar a API
A API já sobe com o `docker-compose`. Acesse em: `http://localhost:3000`.

Para ver os logs:
```bash
docker logs -f veritas_api
```

## Endpoints Principais

### Autenticação
- `POST /api/auth/register` - Criar conta
- `POST /api/auth/login` - Login (Retorna JWT)

### Provas (Requer Header `Authorization: Bearer <token>`)
- `POST /api/proofs/` - Upload de arquivo (Multipart)
- `GET /api/proofs/` - Listar minhas provas
- `GET /api/proofs/:id` - Detalhes da prova

### Verificação (Público)
- `GET /api/verify/:hash` - Verificar existência de um arquivo

**Exemplo de Resposta (Verificação):**
```json
{
  "id": "...",
  "hash": "e0939e...",
  "fileName": "documento.pdf",
  "status": "CONFIRMED",
  "transactionId": "...",
  "merklePath": [],
  "createdAt": "2025-11-26T...",
  "confirmedAt": "2025-11-26T..."
}
```

## Como Funciona o Worker

1. **Upload**: O arquivo é recebido, hasheado e salvo como `PENDING`.
2. **Agrupamento**: A cada 10 segundos, o worker pega todas as provas pendentes.
3. **Merkle Tree**:
   - Se houver 1 prova: Ela é a raiz (Merkle Path vazio).
   - Se houver 2+ provas: Cria-se uma árvore e gera-se o caminho para cada uma.
4. **Ancoragem**: A raiz da árvore é gravada na Bitcoin via `OP_RETURN`.
5. **Confirmação**: As provas são atualizadas para `CONFIRMED` com o ID da transação.

### Exemplo de .env
```env
MONGODB_URI=mongodb://admin:password@localhost:27017
DB_NAME=veritas_signum
JWT_SECRET=change_this_to_a_secure_secret_key_in_production
RUST_LOG=veritas_signum_backend=debug,tower_http=debug
BITCOIN_RPC_URL=http://127.0.0.1:18443
BITCOIN_RPC_USER=admin
BITCOIN_RPC_PASSWORD=password
```