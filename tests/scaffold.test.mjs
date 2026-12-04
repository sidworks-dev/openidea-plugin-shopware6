import assert from "node:assert/strict";
import { test } from "node:test";
import { applicable, defaults, submittedOptions } from "../web/scaffold.mjs";

const component = { kind: "admin-component", options: [
  { name: "mode", type: "string", choices: ["register", "extend", "override"] },
  { name: "target", type: "string" },
  { name: "method", type: "string" },
  { name: "methodGroup", type: "string" },
  { name: "parameters", type: "string" },
  { name: "generateTwig", type: "boolean" },
  { name: "generateScss", type: "boolean" },
] };

test("component form follows PhpStorm's Twig/SCSS defaults", () => {
  assert.deepEqual(defaults(component), {mode:"register",target:"",method:"",methodGroup:"",parameters:"",generateTwig:true,generateScss:true});
});
test("generators without options render and submit an empty option map", () => {
  assert.deepEqual(defaults({kind:"system-config"}),{});
  assert.deepEqual(submittedOptions({kind:"system-config"},{}),{});
});
test("explicit server defaults override the component presentation defaults", () => {
  assert.equal(defaults({ ...component, options:[{name:"generateTwig",type:"boolean",default:false}] }).generateTwig, false);
});
test("registration never submits stale override fields", () => {
  const values = {...defaults(component),target:"sw-product-detail",method:"onSave",methodGroup:"methods",parameters:"args"};
  assert.deepEqual(submittedOptions(component, values), {mode:"register",generateTwig:true,generateScss:true});
});
test("override enables target and method; parameters need a method", () => {
  assert.equal(applicable(component, {mode:"override",method:""}, "target"), true);
  assert.equal(applicable(component, {mode:"override",method:""}, "parameters"), false);
  assert.equal(applicable(component, {mode:"override",method:"onSave"}, "parameters"), true);
});
test("integers remain numbers and blank optional values are omitted", () => {
  const definition={kind:"scheduled-task",options:[{name:"interval",type:"integer"},{name:"description",type:"string"}]};
  assert.deepEqual(submittedOptions(definition,{interval:"300",description:"  "}),{interval:300});
});
test("form values remain data, without evaluating JavaScript", () => {
  const definition={kind:"plugin",options:[{name:"label",type:"string"}]};
  const label="<script>throw new Error('test')</script>";
  assert.deepEqual(submittedOptions(definition,{label}),{label});
});
