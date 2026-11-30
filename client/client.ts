// Script de prueba para Solana Playground (pegar en client.ts)
const lista = web3.Keypair.generate();

// 1) Crear la lista
await pg.program.methods
  .crearLista("Mis tareas")
  .accounts({
    lista: lista.publicKey,
    usuario: pg.wallet.publicKey,
    systemProgram: web3.SystemProgram.programId,
  })
  .signers([lista])
  .rpc();

// 2) Agregar 2 tareas
for (let i = 0; i < 2; i++) {
  await pg.program.methods
    .agregarTarea()
    .accounts({ lista: lista.publicKey, dueno: pg.wallet.publicKey })
    .rpc();
}

// 3) Completar 1 tarea
await pg.program.methods
  .completarTarea()
  .accounts({ lista: lista.publicKey, dueno: pg.wallet.publicKey })
  .rpc();

// 4) Leer el resultado
const datos = await pg.program.account.lista.fetch(lista.publicKey);
console.log("Nombre:", datos.nombre);
console.log("Total:", datos.total);
console.log("Completadas:", datos.completadas);
