import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';
import Dialogo from './Dialogo.svelte';

const aqui = dirname(fileURLToPath(import.meta.url));

function fonte(): string {
  return readFileSync(join(aqui, 'Dialogo.svelte'), 'utf8');
}

function temClasse(markup: string, nome: string): boolean {
  return [...markup.matchAll(/class="([^"]*)"/g)].some((achado) =>
    (achado[1] ?? '').split(' ').includes(nome),
  );
}

const obrigatorios = {
  titulo: 'Limpar fila?',
  aoConfirmar: () => {},
  aoCancelar: () => {},
};

describe('Dialogo', () => {
  it('usa o dialog nativo rotulado e descrito pelo próprio conteúdo', () => {
    const { body } = render(Dialogo, {
      props: { ...obrigatorios, descricao: 'Isto remove as 12 faixas da fila.' },
    });

    expect(body).toContain('<dialog');
    expect(body).toContain('Limpar fila?');
    expect(body).toContain('Isto remove as 12 faixas da fila.');

    const rotulo = body.match(/aria-labelledby="([^"]+)"/)?.[1];
    const descricao = body.match(/aria-describedby="([^"]+)"/)?.[1];

    expect(rotulo).toBeTruthy();
    expect(descricao).toBeTruthy();
    expect(body).toContain(`id="${rotulo}"`);
    expect(body).toContain(`id="${descricao}"`);
  });

  it('não repete papel nem aria-modal que o dialog nativo já entrega', () => {
    const { body } = render(Dialogo, { props: obrigatorios });

    expect(body).not.toContain('role="dialog"');
    expect(body).not.toContain('aria-modal');
  });

  it('nasce com cancelar em secundário e confirmar em primário', () => {
    const { body } = render(Dialogo, { props: obrigatorios });

    expect(body).toContain('Cancelar');
    expect(body).toContain('Confirmar');
    expect(body).toContain('data-variante="secundario"');
    expect(body).toContain('data-variante="primario"');
    expect(body).not.toContain('data-variante="perigo"');
  });

  it('perigo só aparece quando pedido explicitamente', () => {
    const padrao = render(Dialogo, { props: obrigatorios });
    expect(padrao.body).not.toContain('data-variante="perigo"');

    const { body } = render(Dialogo, { props: { ...obrigatorios, tomConfirmar: 'perigo' } });

    expect(body).toContain('data-variante="perigo"');
    expect(body).not.toContain('data-variante="primario"');
  });

  it('respeita os rótulos recebidos', () => {
    const { body } = render(Dialogo, {
      props: { ...obrigatorios, textoConfirmar: 'Limpar fila', textoCancelar: 'Voltar' },
    });

    expect(body).toContain('Limpar fila');
    expect(body).toContain('Voltar');
    expect(body).not.toContain('>Confirmar<');
    expect(body).not.toContain('>Cancelar<');
  });

  it('sem descrição não deixa parágrafo nem aria-describedby órfão', () => {
    const { body } = render(Dialogo, { props: { ...obrigatorios, descricao: '   ' } });

    expect(temClasse(body, 'descricao')).toBe(false);
    expect(body).not.toContain('aria-describedby');
  });

  it('consequência aparece só quando há texto e nunca vazia', () => {
    const semConsequencia = render(Dialogo, { props: obrigatorios });
    expect(temClasse(semConsequencia.body, 'consequencia')).toBe(false);

    const soTexto = render(Dialogo, {
      props: { ...obrigatorios, consequenciaTexto: 'A ordem original continua guardada.' },
    });

    expect(temClasse(soTexto.body, 'consequencia')).toBe(true);
    expect(soTexto.body).toContain('A ordem original continua guardada.');
    expect(temClasse(soTexto.body, 'consequencia-titulo')).toBe(false);

    const soTitulo = render(Dialogo, {
      props: { ...obrigatorios, consequenciaTitulo: 'A ordem original continua guardada.' },
    });

    expect(temClasse(soTitulo.body, 'consequencia-titulo')).toBe(true);
    expect(temClasse(soTitulo.body, 'consequencia-texto')).toBe(false);
  });

  it('todo texto entra como texto, sem html cru', () => {
    const { body } = render(Dialogo, {
      props: { ...obrigatorios, titulo: '<img src=x onerror=alert(1)>' },
    });

    expect(body).toContain('&lt;img src=x onerror=alert(1)>');
    expect(body).not.toContain('<img');
    expect(fonte()).not.toContain('{@html}');
  });

  it('foco inicial fica no cancelar por autofocus', () => {
    const { body } = render(Dialogo, { props: obrigatorios });

    expect(body).toMatch(/<button[^>]*autofocus/);
    expect(body.indexOf('autofocus')).toBeLessThan(body.indexOf('>Cancelar<'));
  });

  it('tripwire: abre por showModal, sem foco por effect nem Escape manual', () => {
    const origem = fonte();

    expect(origem).toContain('showModal()');
    expect(origem).toContain('{@attach montar}');
    expect(origem).not.toContain('$effect');
    expect(origem).not.toContain('svelte:window');
    expect(origem).not.toContain("evento.key === 'Escape'");
  });

  it('tripwire: Escape chega pelo evento cancel do dialog', () => {
    const origem = fonte();

    expect(origem).toContain('oncancel=');
    expect(origem).toContain('caixa?.close()');
  });

  it('tripwire: guarda o foco anterior e devolve no close', () => {
    const origem = fonte();

    expect(origem).toContain('document.activeElement');
    expect(origem).toContain('onclose={devolverFoco}');
    expect(origem).toContain('isConnected');
  });

  it('tripwire: a camada rola e centraliza sem cortar o painel', () => {
    const origem = fonte();

    expect(origem).toContain('place-items: safe center');
    expect(origem).toContain('overflow: auto');
    expect(origem).toContain('max-block-size: 100%');
    expect(origem).toContain('overscroll-behavior: contain');
    expect(origem).toContain('::backdrop');
  });

  it('clique fora não fecha o diálogo', () => {
    const origem = fonte();
    const abertura = origem.match(/<dialog[^>]*>/)?.[0] ?? '';

    expect(abertura).not.toContain('onclick');
    expect(origem).not.toContain('closedby="any"');
    expect(origem).not.toContain('aoFechar');
  });

  it('tripwire: as ações vêm do Botao comum, sem CSS duplicado', () => {
    const origem = fonte();

    expect(origem).toContain("import Botao from './Botao.svelte'");
    expect(origem).not.toContain('.botao {');
    expect(origem).not.toContain('botao-perigo');
  });
});
