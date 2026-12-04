import assert from "node:assert/strict";
import { appendRules, buildCorrectionRules } from "./corrections";

assert.deepEqual(
  buildCorrectionRules("abre o cloud code agora", "abre o Claude Code agora"),
  [{ heard: "cloud code", meant: "Claude Code" }],
  "uma regra por trecho trocado",
);

assert.deepEqual(
  buildCorrectionRules("eu vou casa", "eu vou para casa"),
  [{ heard: "vou", meant: "vou para" }],
  "junta a palavra vizinha quando só entra texto",
);

assert.deepEqual(
  buildCorrectionRules("tudo certo", "tudo   certo"),
  [],
  "texto igual não gera regra",
);

assert.deepEqual(
  buildCorrectionRules("fala cloud.", "fala Claude."),
  [{ heard: "cloud", meant: "Claude" }],
  "tira a pontuação final repetida",
);

const rules = [
  { heard: "a", meant: "b" },
  { heard: "c", meant: "d" },
];
assert.deepEqual(appendRules("A -> x", rules), {
  text: "A -> x\nc -> d",
  added: 1,
});
assert.equal(appendRules("", rules).text, "a -> b\nc -> d");

console.log("corrections: ok");
