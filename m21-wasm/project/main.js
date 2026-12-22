import init, { convert_result } from './pkg/unit_converter.js';

async function main() {
  await init();

  const convert = () => {
    const value = parseFloat(document.getElementById('value').value);
    const from = document.getElementById('from').value.trim();
    const to = document.getElementById('to').value.trim();
    const text = convert_result(value, from, to);
    document.getElementById('result').textContent =
      text === null ? 'ошибка: проверьте единицы' : text;
  };

  document.getElementById('go').addEventListener('click', convert);
}

main();
