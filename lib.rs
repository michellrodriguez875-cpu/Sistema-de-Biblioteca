use anchor_lang::prelude::*;

declare_id!("8FzExampleProgramID11111111111111111111111");

#[program]
pub mod biblioteca_program {
    use super::*;

    // CREATE: Registrar libro
    pub fn registrar_libro(
        ctx: Context<RegistrarLibro>,
        titulo: String,
        autor: String,
        anio: u16,
    ) -> Result<()> {

        let libro = &mut ctx.accounts.libro;

        libro.creador = *ctx.accounts.usuario.key;
        libro.titulo = titulo;
        libro.autor = autor;
        libro.anio = anio;
        libro.disponible = true;

        msg!("Libro registrado correctamente");

        Ok(())
    }

    // UPDATE: cambiar disponibilidad
    pub fn actualizar_libro(
        ctx: Context<ActualizarLibro>,
        disponible: bool
    ) -> Result<()> {

        let libro = &mut ctx.accounts.libro;
        libro.disponible = disponible;

        msg!("Disponibilidad actualizada");

        Ok(())
    }

    // DELETE: eliminar libro
    pub fn eliminar_libro(_ctx: Context<EliminarLibro>) -> Result<()> {

        msg!("Libro eliminado del sistema");

        Ok(())
    }
}

#[account]
pub struct Libro {

    pub creador: Pubkey,
    pub titulo: String,
    pub autor: String,
    pub anio: u16,
    pub disponible: bool,

}

#[derive(Accounts)]
pub struct RegistrarLibro<'info> {

    #[account(
        init,
        payer = usuario,
        space = 8 + 32 + 4 + 50 + 4 + 50 + 2 + 1
    )]
    pub libro: Account<'info, Libro>,

    #[account(mut)]
    pub usuario: Signer<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct ActualizarLibro<'info> {

    #[account(mut, has_one = creador)]
    pub libro: Account<'info, Libro>,

    pub creador: Signer<'info>,
}

#[derive(Accounts)]
pub struct EliminarLibro<'info> {

    #[account(
        mut,
        has_one = creador,
        close = creador
    )]
    pub libro: Account<'info, Libro>,

    pub creador: Signer<'info>,
}
