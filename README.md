# Mini Tareas - Solana

Programa en **Solana** (framework **Anchor**, lenguaje Rust) que guarda una lista de tareas directamente en la blockchain.

## ¿Qué hace?
Cada usuario puede crear una lista y llevar la cuenta de sus tareas:

| Instrucción | Descripción |
|---|---|
| `crear_lista(nombre)` | Crea una lista nueva (nombre de máximo 32 caracteres) |
| `agregar_tarea()` | Suma 1 al total de tareas |
| `completar_tarea()` | Suma 1 a las tareas completadas (no puede superar el total) |

Solo el **dueño** de la lista puede modificarla (validado con `has_one = dueno`).

## Program ID (Devnet)
```
PEGA_AQUI_TU_PROGRAM_ID
```

## Cuenta guardada en la blockchain (`Lista`)
- `dueno` (Pubkey): quién creó la lista
- `nombre` (String): nombre de la lista
- `total` (u32): tareas agregadas
- `completadas` (u32): tareas completadas

## Errores personalizados
- `NombreMuyLargo`: el nombre supera 32 caracteres
- `NoHayPendientes`: se intentó completar más tareas de las que existen

## Cómo probarlo (Solana Playground)
1. Abrir [beta.solpg.io](https://beta.solpg.io) y crear un proyecto Anchor.
2. Copiar `programs/mini_tareas/src/lib.rs` a `src/lib.rs`.
3. Conectar la wallet, tener SOL en Devnet, y dar **Build** y **Deploy**.
4. Copiar `client/client.ts` al cliente de Playground y dar **Run**.

## Evidencia de funcionamiento
Salida esperada del cliente:
```
Nombre: Mis tareas
Total: 2
Completadas: 1
```

*(Aquí van las capturas de pantalla: build, deploy y ejecución del cliente)*

## Autor
TU NOMBRE COMPLETO
