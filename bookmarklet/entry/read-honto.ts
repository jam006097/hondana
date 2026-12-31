import { findHontoReader, hontoReaderPage } from '../honto-reader.ts';
import { runReader } from './run.ts';

runReader(() => findHontoReader(hontoReaderPage(), HONDANA_BOOK_ID));
