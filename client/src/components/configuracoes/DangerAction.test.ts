import { readFileSync } from 'node:fs';
import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';
import DangerAction from './DangerAction.svelte';

const fonte = readFileSync(new URL('./DangerAction.svelte', import.meta.url), 'utf8');

describe('DangerAction', () => {
  it('renderiza o gatilho com tom de perigo e rótulo recebido', () => {
    const { body } = render(DangerAction, {
      props: {
        rotulo: 'Sair da conta',
        titulo: 'Sair da conta?',
        descricao: 'A sessão neste aparelho será encerrada.',
        aoConfirmar: () => Promise.resolve(),
      },
    });

    expect(body).toContain('Sair da conta');
    expect(body).toContain('data-variante="perigo"');
  });

  it('usa o Dialogo comum, que foca Cancelar e fecha no Esc', () => {
    expect(fonte).toContain("import Dialogo from '../comum/Dialogo.svelte'");
    expect(fonte).toContain('tomConfirmar="perigo"');
    expect(fonte).toContain('aoCancelar={cancelar}');
    expect(fonte).not.toContain('svelte:window');
  });

  it('confirmar fecha antes de enviar a intenção', () => {
    const fechamento = fonte.indexOf('aberto = false;');
    const envio = fonte.indexOf('void aoConfirmar();');

    expect(fechamento).toBeGreaterThan(-1);
    expect(envio).toBeGreaterThan(fechamento);
  });
});
