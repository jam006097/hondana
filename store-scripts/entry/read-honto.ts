import { findHontoReader, hontoReaderPage } from '../stores/honto/reader.ts';
import { runReader } from './run.ts';

runReader(() => findHontoReader(hontoReaderPage(), HONDANA_BOOK_ID));
