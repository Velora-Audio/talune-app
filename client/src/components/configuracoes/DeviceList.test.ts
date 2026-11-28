import { readFileSync } from 'node:fs';
import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';
import DeviceList from './DeviceList.svelte';

const fonte = readFileSync(new URL('./DeviceList.svelte', import.meta.url), 'utf8');

const dispositivos = [
  { id: 'alto-falantes', name: 'Alto-falantes', isDefault: true },
  { id: 'fones', name: 'Fones USB', isDefault: false },
];

function propriedades(parcial: Record<string, unknown> = {}) {
  return {
    rotulo: 'Saída de áudio',
    dispositivos,
    selecionado: 'alto-falantes',
    aoSelecionar: () => Promise.resolve(),
    aoRecarregar: () => Promise.resolve(),
    ...parcial,
  };
}

describe('DeviceList', () => {
  it('lista os dispositivos com o padrão marcado e o selecionado', () => {
    const { body } = render(DeviceList, { props: propriedades() });

    expect(body).toContain('<select');
    expect(body).toContain('Alto-falantes (padrão)');
    expect(body).toContain('Fones USB');
    expect(body).toMatch(/<option value="alto-falantes"[^>]*>/);
    expect(body).toContain('Recarregar');
  });

  it('carregando usa esqueleto com status acessível', () => {
    const { body } = render(DeviceList, {
      props: propriedades({ dispositivos: null, carregando: true }),
    });

    expect(body).toContain('role="status"');
    expect(body).toContain('Carregando saídas de áudio');
    expect(body).toContain('Recarregando…');
  });

  it('erro vira alerta com tentativa de novo', () => {
    const { body } = render(DeviceList, {
      props: propriedades({ dispositivos: null, erro: 'O engine não respondeu.' }),
    });

    expect(body).toContain('role="alert"');
    expect(body).toContain('O engine não respondeu.');
    expect(body).toContain('Tentar de novo');
  });

  it('lista vazia mostra estado vazio', () => {
    const { body } = render(DeviceList, {
      props: propriedades({ dispositivos: [] }),
    });

    expect(body).toContain('Nenhuma saída encontrada');
  });

  it('fallback aparece como linha de status', () => {
    const { body } = render(DeviceList, {
      props: propriedades({ fallback: 'Modo exclusivo caiu para compartilhado.' }),
    });

    expect(body).toContain('role="status"');
    expect(body).toContain('Modo exclusivo caiu para compartilhado.');
  });

  it('padrão do sistema é a primeira opção e vale nulo', () => {
    const { body } = render(DeviceList, { props: propriedades({ selecionado: null }) });

    expect(body).toMatch(/<option value=""[^>]*>Padrão do sistema<\/option>/);
    expect(body.indexOf('Padrão do sistema')).toBeLessThan(body.indexOf('Alto-falantes'));
  });

  it('selecionar envia a intenção no change', () => {
    expect(fonte).toContain('onchange={trocar}');
    expect(fonte).toContain("alvo.value === '' ? null : alvo.value");
    expect(fonte).toContain('void aoRecarregar');
  });
});
