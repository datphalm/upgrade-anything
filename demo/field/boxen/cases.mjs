import process from 'node:process';
import {pathToFileURL} from 'node:url';

const {default: boxen} = await import(pathToFileURL(`${process.cwd()}/index.js`));
process.stdout.columns = 60;

const cases = {
	ascii: ['A reproducible terminal box', {padding: 1, borderStyle: 'round'}],
	wide: ['你好 世界\nコンソール', {padding: {left: 1, right: 1}, textAlignment: 'center'}],
	combining: ['Cafe\u0301 and nai\u0308ve', {title: 'Accents', titleAlignment: 'right'}],
	emoji: ['👩🏽‍💻 👨‍👩‍👧‍👦 🇯🇵', {padding: 1, title: 'Unicode', borderStyle: 'double'}],
	ansi: ['\u001B[31mRed terminal text\u001B[39m\nplain', {width: 28, textAlignment: 'right'}],
	wrapping: ['Unicode 你好 and long words wrap across several lines of the same box.', {
		width: 24, padding: {left: 1, right: 1}, title: 'Wrapping', textAlignment: 'center',
	}],
};

const name = process.argv[2];
if (!Object.hasOwn(cases, name)) {
	throw new Error(`Unknown rendering case: ${name}`);
}

console.log(JSON.stringify({
	schema: 'upgrade-anything/boxen-behavior@1',
	case: name,
	output: boxen(...cases[name]),
}));
