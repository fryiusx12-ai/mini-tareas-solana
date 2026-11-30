use anchor_lang::prelude::*;

// IMPORTANTE: reemplaza este ID por tu Program ID real de Devnet
declare_id!("FKekJcXQKw1xcTiZkqdM2YqDcs4Lxo9sf9Y8ZDuzRFFz");

#[program]
pub mod mini_tareas {
    use super::*;

    // Crea una lista nueva con un nombre
    pub fn crear_lista(ctx: Context<CrearLista>, nombre: String) -> Result<()> {
        require!(nombre.len() <= 32, ErrorTareas::NombreMuyLargo);
        let lista = &mut ctx.accounts.lista;
        lista.dueno = ctx.accounts.usuario.key();
        lista.nombre = nombre;
        lista.total = 0;
        lista.completadas = 0;
        Ok(())
    }

    // Suma una tarea a la lista
    pub fn agregar_tarea(ctx: Context<ModificarLista>) -> Result<()> {
        ctx.accounts.lista.total += 1;
        Ok(())
    }

    // Marca una tarea como completada
    pub fn completar_tarea(ctx: Context<ModificarLista>) -> Result<()> {
        let lista = &mut ctx.accounts.lista;
        require!(lista.completadas < lista.total, ErrorTareas::NoHayPendientes);
        lista.completadas += 1;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct CrearLista<'info> {
    #[account(init, payer = usuario, space = 8 + 32 + 4 + 32 + 4 + 4)]
    pub lista: Account<'info, Lista>,
    #[account(mut)]
    pub usuario: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct ModificarLista<'info> {
    #[account(mut, has_one = dueno)]
    pub lista: Account<'info, Lista>,
    pub dueno: Signer<'info>,
}

#[account]
pub struct Lista {
    pub dueno: Pubkey,
    pub nombre: String,
    pub total: u32,
    pub completadas: u32,
}

#[error_code]
pub enum ErrorTareas {
    #[msg("El nombre es muy largo (máximo 32 letras)")]
    NombreMuyLargo,
    #[msg("No hay tareas pendientes por completar")]
    NoHayPendientes,
}
